//! Locked compiler cache policy and installation. Asset extraction is isolated below.

mod archive;

use self::archive::extract_archive;
use crate::storage::sha256_file;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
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

fn is_github_host(raw_url: &str) -> bool {
    url::Url::parse(raw_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .map(|host| {
            host == "github.com"
                || host == "api.github.com"
                || host.ends_with(".githubusercontent.com")
        })
        .unwrap_or(false)
}

async fn resolve_mirror_prefix(state: &AppState) -> Option<String> {
    if let Ok(env_mirror) = std::env::var("WASMLINE_UI_UPDATE_MIRROR") {
        let trimmed = env_mirror.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.trim_end_matches('/').to_string());
        }
    }
    if let Ok(Some(raw)) = crate::db::settings::read_ui(&state.pool).await {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(mirror) = val.get("updateMirror").and_then(|v| v.as_str()) {
                let trimmed = mirror.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.trim_end_matches('/').to_string());
                }
            }
        }
    }
    None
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
        let digest = sha256_file(&executable)
            .with_context(|| format!("hashing {}", executable.display()))?;
        if digest.eq_ignore_ascii_case(&asset.executable_sha256) {
            if asset.build_host == config.build_host {
                verify_compiler(&executable, expected_version_for_asset(state, asset))?;
            }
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
    if asset.build_host == config.build_host {
        verify_compiler(&executable, expected_version_for_asset(state, asset))?;
    }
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

fn profile_id_for_asset(state: &AppState, asset: &CompilerAsset) -> String {
    state
        .lock
        .profile_compiler_bindings
        .iter()
        .find(|binding| {
            binding.compiler_archive_sha256 == asset.archive_sha256
                && binding.build_host == asset.build_host
        })
        .map(|binding| binding.profile_id.clone())
        .unwrap_or_default()
}

pub fn asset_key(asset: &CompilerAsset) -> String {
    format!("{}:{}", asset.archive_sha256, asset.build_host)
}

/// Cancels an active compiler download matching either `(profile_id, build_host)` or the
/// underlying shared `(archive_sha256, build_host)` key (so CRANELIFT/PULLEY sharing one archive
/// can always be cancelled from either profile ID).
pub async fn cancel_compiler_download(state: &AppState, profile_id: &str, build_host: &str) -> bool {
    let mut keys_to_try = vec![format!("{profile_id}:{build_host}")];
    if let Some(asset) = wasmline_ui_core::aot::compiler_asset_for(&state.lock, profile_id, build_host) {
        keys_to_try.push(asset_key(&asset));
    }
    let mut cancelled = false;
    {
        let cancels = state.compiler_cancels.lock().await;
        for key in &keys_to_try {
            if let Some(flag) = cancels.get(key) {
                flag.store(true, Ordering::SeqCst);
                cancelled = true;
            }
        }
    }
    if cancelled {
        let mut downloads = state.compiler_downloads.lock().await;
        for entry in downloads.values_mut() {
            if entry.build_host == build_host
                && (entry.profile_id == profile_id || keys_to_try.contains(&entry.key))
            {
                entry.status = "cancelled".into();
                entry.speed_bytes_per_sec = 0;
            }
        }
    }
    cancelled
}

pub async fn install_compiler(state: &AppState, asset: &CompilerAsset) -> Result<PathBuf> {
    let config = &state.config;
    if config.offline {
        bail!("offline mode is enabled; compiler downloads are disabled");
    }

    let dl_key = asset_key(asset);
    let asset_lock = state.compiler_asset_lock(&dl_key).await;
    let _singleflight_guard = asset_lock.lock().await;

    // Re-check after acquiring singleflight lock: another concurrent request may have finished installing.
    let existing_exec = executable_path(config, asset);
    if is_installed(config, asset) {
        if let Ok(digest) = sha256_file(&existing_exec) {
            if digest.eq_ignore_ascii_case(&asset.executable_sha256) {
                return Ok(existing_exec);
            }
        }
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

    let profile_id = profile_id_for_asset(state, asset);
    let cancel_flag = Arc::new(AtomicBool::new(false));
    state
        .compiler_cancels
        .lock()
        .await
        .insert(dl_key.clone(), cancel_flag.clone());

    {
        let mut downloads = state.compiler_downloads.lock().await;
        downloads.insert(
            dl_key.clone(),
            CompilerDownloadProgress {
                key: dl_key.clone(),
                profile_id: profile_id.clone(),
                archive_name: asset.archive_name.clone(),
                build_host: asset.build_host.clone(),
                cache_dir: destination.display().to_string(),
                status: "downloading".into(),
                downloaded_bytes: 0,
                total_bytes: asset.archive_size,
                speed_bytes_per_sec: 0,
                percent: 0.0,
                error: None,
            },
        );
    }

    let mirror_prefix = resolve_mirror_prefix(state).await;

    let result: Result<()> = async {
        let mut candidate_urls: Vec<String> = Vec::new();
        for url in &asset.download_urls {
            if let Some(ref prefix) = mirror_prefix {
                if is_github_host(url) {
                    candidate_urls.push(format!("{prefix}/{url}"));
                }
            }
            candidate_urls.push(url.clone());
        }

        let mut response = None;
        let mut last_error = None;
        for url in &candidate_urls {
            if cancel_flag.load(Ordering::SeqCst) {
                bail!("compiler download cancelled by user");
            }
            let mut request = state.http.get(url);
            if let Some(token) = &config.github_token {
                if is_github_host(url) {
                    request = request.bearer_auth(token);
                }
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
        let response = response
            .ok_or_else(|| last_error.unwrap_or_else(|| anyhow!("no download URL for compiler asset")))?;
        let total_bytes = response
            .content_length()
            .unwrap_or(asset.archive_size)
            .max(asset.archive_size);
        if total_bytes > 256 * 1024 * 1024 {
            bail!("compiler archive exceeds 256 MiB limit");
        }

        let mut file = tokio::fs::File::create(&archive_path)
            .await
            .with_context(|| format!("creating temp archive {}", archive_path.display()))?;
        let mut hasher = Sha256::new();
        let mut downloaded_total: u64 = 0;
        let mut stream = response.bytes_stream();
        let mut last_tick = std::time::Instant::now();
        let mut bytes_since_tick: u64 = 0;
        let mut smoothed_speed: f64 = 0.0;

        while let Some(chunk) = stream.next().await {
            if cancel_flag.load(Ordering::SeqCst) {
                bail!("compiler download cancelled by user");
            }
            let chunk = chunk.context("reading compiler archive")?;
            downloaded_total = downloaded_total.saturating_add(chunk.len() as u64);
            if downloaded_total > 256 * 1024 * 1024 {
                bail!("compiler archive exceeds 256 MiB limit");
            }
            hasher.update(&chunk);
            file.write_all(&chunk)
                .await
                .context("writing compiler archive chunk")?;
            bytes_since_tick += chunk.len() as u64;
            let now = std::time::Instant::now();
            let dt = now.duration_since(last_tick).as_secs_f64();
            if dt >= 0.12 || downloaded_total >= total_bytes {
                let instant_speed = if dt > 0.001 {
                    bytes_since_tick as f64 / dt
                } else {
                    0.0
                };
                smoothed_speed = if smoothed_speed <= 0.0 {
                    instant_speed
                } else {
                    smoothed_speed * 0.65 + instant_speed * 0.35
                };
                last_tick = now;
                bytes_since_tick = 0;
                let pct = if total_bytes > 0 {
                    ((downloaded_total as f64 / total_bytes as f64) * 100.0).min(100.0)
                } else {
                    0.0
                };
                if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
                    entry.downloaded_bytes = downloaded_total;
                    entry.total_bytes = total_bytes;
                    entry.speed_bytes_per_sec = smoothed_speed.round().max(0.0) as u64;
                    entry.percent = pct;
                }
            }
        }
        file.flush().await?;
        drop(file);

        if cancel_flag.load(Ordering::SeqCst) {
            bail!("compiler download cancelled by user");
        }

        if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
            entry.status = "verifying".into();
            entry.downloaded_bytes = downloaded_total;
            entry.percent = 100.0;
            entry.speed_bytes_per_sec = 0;
        }

        if downloaded_total != asset.archive_size {
            bail!(
                "Compiler archive '{}' size mismatch: expected {}, got {}",
                asset.archive_name,
                asset.archive_size,
                downloaded_total
            );
        }
        let archive_digest = hex::encode(hasher.finalize());
        if archive_digest != asset.archive_sha256 {
            bail!(
                "Compiler archive '{}' SHA-256 mismatch.",
                asset.archive_name
            );
        }

        if let Some(entry) = state.compiler_downloads.lock().await.get_mut(&dl_key) {
            entry.status = "installing".into();
        }

        let archive_for_extract = archive_path.clone();
        let staging_for_extract = staging.clone();
        let format = asset.archive_format.clone();
        tokio::task::spawn_blocking(move || {
            extract_archive(&archive_for_extract, &staging_for_extract, &format)
        })
        .await
        .context("archive extraction task failed")??;

        let staged_executable = staging.join(&asset.executable_relative_path);
        let staged_executable = staged_executable.canonicalize().with_context(|| {
            format!(
                "compiler executable missing after extraction: {}",
                asset.executable_relative_path
            )
        })?;
        let staging_canonical = staging.canonicalize()?;
        if !staged_executable.starts_with(&staging_canonical) || !staged_executable.is_file() {
            bail!(
                "compiler archive '{}' is missing '{}'",
                asset.archive_name,
                asset.executable_relative_path
            );
        }
        let executable_digest = sha256_file(&staged_executable)?;
        if executable_digest != asset.executable_sha256 {
            bail!(
                "Compiler executable '{}' SHA-256 mismatch.",
                asset.archive_name
            );
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&staged_executable)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&staged_executable, perms)?;
        }
        if asset.build_host == config.build_host {
            let expected_version = expected_version_for_asset(state, asset).to_string();
            if !expected_version.is_empty() {
                verify_compiler(&staged_executable, &expected_version)?;
            }
        }
        if destination.exists() {
            std::fs::remove_dir_all(&destination).ok();
        }
        std::fs::rename(&staging, &destination)
            .with_context(|| "publishing compiler cache directory")?;
        write_marker(asset, &destination)?;
        Ok(())
    }
    .await;

    state.compiler_cancels.lock().await.remove(&dl_key);
    let was_cancelled = cancel_flag.load(Ordering::SeqCst);

    {
        let mut downloads = state.compiler_downloads.lock().await;
        if let Some(entry) = downloads.get_mut(&dl_key) {
            entry.speed_bytes_per_sec = 0;
            match &result {
                Ok(()) => {
                    entry.status = "completed".into();
                    entry.percent = 100.0;
                }
                Err(error) if was_cancelled => {
                    entry.status = "cancelled".into();
                    entry.error = Some(format!("{error:#}"));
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
    crate::webhooks::dispatch_event(
        state,
        "compiler.installed",
        json!({
            "profileId": profile_id,
            "buildHost": asset.build_host,
            "archiveName": asset.archive_name,
            "archiveSha256": asset.archive_sha256,
        }),
    );
    Ok(executable_path(config, asset))
}

pub fn remove_compiler(config: &crate::config::Config, asset: &CompilerAsset) -> Result<()> {
    let directory = cache_dir(config, asset);
    let root = config
        .cache_dir
        .canonicalize()
        .unwrap_or_else(|_| config.cache_dir.clone());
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
