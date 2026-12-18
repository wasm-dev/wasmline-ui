use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use sha2::{Digest, Sha256};
use wasmline_ui_core::aot::CompilerAsset;
use wasmline_ui_core::compiler::verify_compiler;

use crate::state::AppState;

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

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn write_marker(config: &crate::config::Config, asset: &CompilerAsset, directory: &Path) -> Result<()> {
    let marker = directory.join(".wasmline-aot-compiler");
    let content = format!(
        "archiveSha256={}\nexecutableSha256={}\nbuildHost={}\n",
        asset.archive_sha256, asset.executable_sha256, asset.build_host
    );
    std::fs::write(marker, content)?;
    let _ = config;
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
        if let Some(length) = response.content_length() {
            if length > 256 * 1024 * 1024 {
                bail!("compiler archive exceeds 256 MiB limit");
            }
        }
        let bytes = response.bytes().await.context("reading compiler archive")?;
        if bytes.len() as u64 != asset.archive_size {
            bail!(
                "Compiler archive '{}' size mismatch: expected {}, got {}",
                asset.archive_name,
                asset.archive_size,
                bytes.len()
            );
        }
        let archive_digest = hex::encode(Sha256::digest(&bytes));
        if archive_digest != asset.archive_sha256 {
            bail!("Compiler archive '{}' SHA-256 mismatch.", asset.archive_name);
        }
        std::fs::write(&archive_path, &bytes)?;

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
        write_marker(config, asset, &destination)?;
        Ok(())
    }
    .await;

    let _ = std::fs::remove_file(&archive_path);
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    result?;
    Ok(executable_path(config, asset))
}

fn extract_archive(archive: &Path, staging: &Path, format: &str) -> Result<()> {
    std::fs::create_dir_all(staging)?;
    match format {
        "TAR_GZ" | "TAR" => {
            let file = std::fs::File::open(archive)?;
            if format == "TAR_GZ" {
                let decoder = flate2::read::GzDecoder::new(file);
                let mut archive = tar::Archive::new(decoder);
                archive.unpack(staging)?;
            } else {
                let mut archive = tar::Archive::new(file);
                archive.unpack(staging)?;
            }
        }
        "ZIP" => {
            let file = std::fs::File::open(archive)?;
            let mut zip = zip::ZipArchive::new(file)?;
            for index in 0..zip.len() {
                let mut entry = zip.by_index(index)?;
                let Some(enclosed) = entry.enclosed_name() else {
                    bail!("zip entry escapes extraction directory");
                };
                let target = staging.join(enclosed);
                if entry.is_dir() {
                    std::fs::create_dir_all(&target)?;
                } else {
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent)?;
                    }
                    let mut output = std::fs::File::create(&target)?;
                    std::io::copy(&mut entry, &mut output)?;
                }
            }
        }
        other => bail!("unsupported compiler archive format '{other}'"),
    }
    Ok(())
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

pub fn directory_size(path: &Path) -> u64 {
    fn walk(path: &Path, total: &mut u64) {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    walk(&entry_path, total);
                } else if let Ok(meta) = entry.metadata() {
                    *total += meta.len();
                }
            }
        }
    }
    let mut total = 0;
    walk(path, &mut total);
    total
}
