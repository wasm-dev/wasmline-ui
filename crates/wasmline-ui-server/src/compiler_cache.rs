//! Locked compiler cache policy and installation. Asset extraction is isolated below.

mod archive;

use self::archive::extract_archive;
use crate::storage::sha256_file;

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use wasmline_ui_core::aot::CompilerAsset;
use wasmline_ui_core::compiler::verify_compiler;

use crate::state::{AppState, CompilerDownloadProgress};

pub fn cache_dir(config: &crate::config::Config, asset: &CompilerAsset) -> PathBuf {
    let prefix = asset.archive_sha256.get(0..2).unwrap_or("00");
    config
        .cache_dir
        .join("sha256")
        .join(prefix)
        .join(&asset.archive_sha256)
        .join(&asset.build_host)
}

pub fn executable_path(config: &crate::config::Config, asset: &CompilerAsset) -> PathBuf {
    cache_dir(config, asset).join(&asset.executable_relative_path)
}

pub fn is_installed(config: &crate::config::Config, asset: &CompilerAsset) -> bool {
    let dir = cache_dir(config, asset);
    let marker = dir.join(".wasmline-aot-compiler");
    let executable = dir.join(&asset.executable_relative_path);
    marker.is_file() && executable.is_file()
}

fn write_marker(asset: &CompilerAsset, directory: &Path) -> Result<()> {
    let marker = directory.join(".wasmline-aot-compiler");
    let content = format!(
        "archiveSha256={}\nexecutableSha256={}\nbuildHost={}\n",
        asset.archive_sha256, asset.executable_sha256, asset.build_host
    );
    std::fs::write(marker, content)?;
    Ok(())
}

/// Returns a verified compiler executable, optionally downloading and installing the locked asset.
pub async fn ensure_compiler(
    state: &AppState,
    asset: &CompilerAsset,
    auto_download: bool,
) -> Result<PathBuf> {
    let config = &state.config;
    let executable = executable_path(config, asset);
    if is_installed(config, asset) {
        let digest = sha256_file(&executable).with_context(|| format!("hashing {}", executable.display()))?;
        if digest.eq_ignore_ascii_case(&asset.executable_sha256) {
            verify_compiler(&executable, expected_version_for_asset(state, asset))?;
            return Ok(executable);
        }
    }
    if config.offline {
        bail!(
            "compiler asset {} / {} is not installed and the server is offline",
            asset.archive_name,
            asset.build_host
        );
    }
    if !auto_download {
        bail!(
            "compiler asset {} / {} is not installed; enable autoDownload to download it",
            asset.archive_name,
            asset.build_host
        );
    }
    install_compiler(state, asset).await?;
    verify_compiler(&executable, expected_version_for_asset(state, asset))?;
    Ok(executable)
}

fn expected_version_for_asset<'a>(state: &'a AppState, asset: &CompilerAsset) -> &'a str {
    state
        .lock
        .profiles
        .iter()
        .find(|profile| {
            state.lock.profile_compiler_bindings.iter().any(|binding| {
                binding.profile_id == profile.id
                    && binding.compiler_archive_sha256 == asset.archive_sha256
                    && binding.build_host == asset.build_host
            })
        })
        .map(|profile| profile.wasmtime_version.as_str())
        .unwrap_or("")
}

pub async fn install_compiler(state: &AppState, asset: &CompilerAsset) -> Result<PathBuf> {
    let config = &state.config;
    if config.offline {
        bail!("offline mode is enabled; compiler downloads are disabled");
    }
    let destination = cache_dir(config, asset);
    let parent = destination
        .parent()
        .ok_or_else(|| anyhow!("invalid compiler cache destination"))?
        .to_path_buf();
    std::fs::create_dir_all(&parent)?;
    let temp_suffix = uuid::Uuid::new_v4().simple().to_string();
    let archive_path = parent.join(format!(".download-{temp_suffix}.tmp"));
    let staging = parent.join(format!(".install-{temp_suffix}"));

    let dl_key = format!("{}:{}", asset.archive_sha256, asset.build_host);
    {
        let mut downloads = state.compiler_downloads.lock().await;
        downloads.insert(
            dl_key.clone(),
            CompilerDownloadProgress {
                key: dl_key.clone(),
                archive_name: asset.archive_name.clone(),
                build_host: asset.build_host.clone(),
                status: "downloading".into(),
                downloaded_bytes: 0,
                total_bytes: asset.archive_size,
                speed_bytes_per_sec: 0,
                percent: 0.0,
                error: None,
            },
        );
    }

    let result: Result<()> = async {
        let mut response = None;
        let mut last_error = None;
        for url in &asset.download_urls {
            let mut request = state.http.get(url);
            if let Some(token) = &config.github_token {
                request = request.bearer_auth(token);
            }
            match request.send().await {
                Ok(resp) if resp.status().is_success() => {
                    response = Some(resp);
                    break;
                }
                Ok(resp) => last_error = Some(anyhow!("HTTP {} from {url}", resp.status())),
                Err(error) => last_error = Some(anyhow!("request to {url} failed: {error}")),
            }
        }
        let response = response.ok_or_else(|| last_error.unwrap_or_else(|| anyhow!("no download URL for compiler asset")))?;
        let total_bytes = response.content_length().unwrap_or(asset.archive_size).max(asset.archive_size);
        if total_bytes > 256 * 1024 * 1024 {
            bail!("compiler archive exceeds 256 MiB limit");
        }

        let mut bytes = Vec::with_capacity((asset.archive_size as usize).min(64 * 1024 * 1024));
        let mut stream = response.bytes_stream();
        let mut last_tick = std::time::Instant::now();
        let mut bytes_since_tick: u64 = 0;
        let mut smoothed_speed: f64 = 0.0;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("reading compiler archive")?;
            bytes.extend_from_slice(&chunk);
            if bytes.len() > 256 * 1024 * 1024 {
                bail!("compiler archive exceeds 256 MiB limit");
            }
            bytes_since_tick += chunk.len() as u64;
            let now = std::time::Instant::now();
            let dt = now.duration_since(last_tick).as_secs_f64();
            if dt >= 0.12 || bytes.len() as u64 >= total_bytes {
                let instant_speed = if dt > 0.001 { bytes_since_tick as f64 / dt } else { 0.0 };
                smoothed_speed = if smoothed_speed <= 0.0 {
                    instant_speed
                } else {
                    smoothed_speed * 0.65 + instant_speed * 0.35
                };
                last_tick = now;
                bytes_since_tick = 0;
                let downloaded = bytes.len() as u64;
                let pct = if total_bytes > 0 {
                    ((downloaded as f64 / total_bytes as f64) * 100.0).min(100.0)
                } else {
                    0.0
                };
                if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
                    entry.downloaded_bytes = downloaded;
                    entry.total_bytes = total_bytes;
                    entry.speed_bytes_per_sec = smoothed_speed.round().max(0.0) as u64;
                    entry.percent = pct;
                }
            }
        }

        if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
            entry.status = "verifying".into();
            entry.downloaded_bytes = bytes.len() as u64;
            entry.percent = 100.0;
            entry.speed_bytes_per_sec = 0;
        }

        if bytes.len() as u64 != asset.archive_size {
            bail!(
                "Compiler archive '{}' size mismatch: expected {}, got {}",
                asset.archive_name,
                asset.archive_size,
                bytes.len()
            );
        }
        let archive_digest = crate::storage::sha256_bytes(&bytes);
        if archive_digest != asset.archive_sha256 {
            bail!("Compiler archive '{}' SHA-256 mismatch.", asset.archive_name);
        }
        std::fs::write(&archive_path, &bytes)?;

        if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
            entry.status = "installing".into();
        }

        let archive_for_extract = archive_path.clone();
        let staging_for_extract = staging.clone();
        let format = asset.archive_format.clone();
        tokio::task::spawn_blocking(move || extract_archive(&archive_for_extract, &staging_for_extract, &format))
            .await
            .context("archive extraction task failed")??;

        let staged_executable = staging.join(&asset.executable_relative_path);
        let staged_executable = staged_executable
            .canonicalize()
            .with_context(|| format!("compiler executable missing after extraction: {}", asset.executable_relative_path))?;
        let staging_canonical = staging.canonicalize()?;
        if !staged_executable.starts_with(&staging_canonical) || !staged_executable.is_file() {
            bail!("compiler archive '{}' is missing '{}'", asset.archive_name, asset.executable_relative_path);
        }
        let executable_digest = sha256_file(&staged_executable)?;
        if executable_digest != asset.executable_sha256 {
            bail!("Compiler executable '{}' SHA-256 mismatch.", asset.archive_name);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&staged_executable)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&staged_executable, perms)?;
        }
        let expected_version = expected_version_for_asset(state, asset).to_string();
        if !expected_version.is_empty() {
            verify_compiler(&staged_executable, &expected_version)?;
        }
        if destination.exists() {
            std::fs::remove_dir_all(&destination).ok();
        }
        std::fs::rename(&staging, &destination).with_context(|| "publishing compiler cache directory")?;
        write_marker(asset, &destination)?;
        Ok(())
    }
    .await;

    {
        let mut downloads = state.compiler_downloads.lock().await;
        if let Some(entry) = downloads.get_mut(&dl_key) {
            entry.speed_bytes_per_sec = 0;
            match &result {
                Ok(()) => {
                    entry.status = "completed".into();
                    entry.percent = 100.0;
                }
                Err(error) => {
                    entry.status = "failed".into();
                    entry.error = Some(format!("{error:#}"));
                }
            }
        }
    }

    let _ = std::fs::remove_file(&archive_path);
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    result?;
    Ok(executable_path(config, asset))
}

pub fn remove_compiler(config: &crate::config::Config, asset: &CompilerAsset) -> Result<()> {
    let directory = cache_dir(config, asset);
    let root = config.cache_dir.canonicalize().unwrap_or_else(|_| config.cache_dir.clone());
    let normalized = directory
        .canonicalize()
        .unwrap_or_else(|_| directory.clone());
    if !normalized.starts_with(&root) {
        bail!("refusing to remove path outside compiler cache");
    }
    if normalized.exists() {
        std::fs::remove_dir_all(&normalized)?;
    }
    Ok(())
}
