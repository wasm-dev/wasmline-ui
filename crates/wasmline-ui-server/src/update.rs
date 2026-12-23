use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{anyhow, bail, Context, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::{UpdateAction, UpdateArgs};
use crate::state::UpdateTaskProgress;

pub const DEFAULT_UPDATE_REPO: &str = "wasm-dev/wasmline-ui";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub update_available: bool,
    pub published_at: Option<String>,
    pub release_url: String,
    pub release_notes: String,
    pub target: String,
    pub asset_name: String,
    pub download_url: String,
    pub checksum_url: Option<String>,
    pub asset_size: Option<u64>,
    pub install_path: String,
    pub can_self_replace: bool,
    pub managed_by_package_manager: bool,
    pub package_manager_command: Option<String>,
    pub suggested_user_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyUpdateResult {
    pub updated: bool,
    pub previous_version: String,
    pub new_version: String,
    pub tag_name: String,
    pub install_path: String,
    pub checksum_verified: bool,
    pub restarting: bool,
    pub restarted_service: bool,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubReleasePayload {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAssetPayload>,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubAssetPayload {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: Option<u64>,
}

#[derive(Debug, Clone)]
struct CachedReleaseEntry {
    repo: String,
    etag: String,
    release: GitHubReleasePayload,
}

static RELEASE_ETAG_CACHE: OnceLock<Mutex<Option<CachedReleaseEntry>>> = OnceLock::new();

fn release_cache() -> &'static Mutex<Option<CachedReleaseEntry>> {
    RELEASE_ETAG_CACHE.get_or_init(|| Mutex::new(None))
}

pub fn current_target() -> Result<(&'static str, &'static str)> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    return Ok(("x86_64-unknown-linux-gnu", "tar.gz"));

    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    return Ok(("aarch64-unknown-linux-gnu", "tar.gz"));

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    return Ok(("aarch64-apple-darwin", "tar.gz"));

    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    return Ok(("x86_64-apple-darwin", "tar.gz"));

    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    return Ok(("x86_64-pc-windows-msvc", "zip"));

    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64"),
    )))]
    bail!(
        "prebuilt self-update binaries are not published for {}-{}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
}

pub fn update_repo() -> String {
    std::env::var("WASMLINE_UI_UPDATE_REPO")
        .ok()
        .map(|value| value.trim().trim_matches('/').to_string())
        .filter(|value| value.contains('/'))
        .unwrap_or_else(|| DEFAULT_UPDATE_REPO.to_string())
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64, Option<String>)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let without_build = trimmed.split('+').next()?;
    let (core, pre) = match without_build.split_once('-') {
        Some((left, right)) => (left, Some(right.to_string())),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch, pre))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some((la, lb, lc, lpre)), Some((ca, cb, cc, cpre))) => {
            if (la, lb, lc) != (ca, cb, cc) {
                return (la, lb, lc) > (ca, cb, cc);
            }
            match (lpre, cpre) {
                (None, Some(_)) => true,
                (Some(_), None) => false,
                (Some(lp), Some(cp)) => lp > cp,
                (None, None) => false,
            }
        }
        _ => latest.trim().trim_start_matches(['v', 'V']) != current.trim().trim_start_matches(['v', 'V']),
    }
}

pub fn apply_mirror(url: &str, mirror: Option<&str>) -> Result<String> {
    let Some(prefix) = mirror.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(url.to_string());
    };
    if !prefix.starts_with("http://") && !prefix.starts_with("https://") {
        bail!("mirror prefix must start with http:// or https://");
    }
    let normalized = prefix.trim_end_matches('/');
    Ok(format!("{normalized}/{url}"))
}

pub fn parse_sha256_file(contents: &str, expected_filename: &str) -> Option<String> {
    let mut fallback: Option<String> = None;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let digest = parts.next()?;
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let lower = digest.to_ascii_lowercase();
        match parts.next() {
            Some(name) => {
                let clean = name.trim_start_matches('*');
                if clean == expected_filename || clean.ends_with(&format!("/{expected_filename}")) {
                    return Some(lower);
                }
                if fallback.is_none() {
                    fallback = Some(lower);
                }
            }
            None => return Some(lower),
        }
    }
    fallback
}

pub fn user_install_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("wasmline-ui").join("bin").join("wasmline-ui.exe"))
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|home| home.join(".local").join("bin").join("wasmline-ui"))
    }
}

fn is_system_managed_path(path: &Path) -> bool {
    #[cfg(target_os = "linux")]
    {
        let text = path.to_string_lossy();
        text.starts_with("/usr/bin/") || text.starts_with("/usr/sbin/") || text.starts_with("/bin/")
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        false
    }
}

pub fn is_dir_writable(dir: &Path) -> bool {
    if !dir.exists() {
        return false;
    }
    let probe = dir.join(format!(".wasmline-ui-write-probe-{}", uuid::Uuid::new_v4()));
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn build_http_client(proxy: Option<&str>) -> Result<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .user_agent(format!("wasmline-ui/{CURRENT_VERSION}"))
        .timeout(std::time::Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::limited(8));
    if let Some(proxy_url) = proxy.map(str::trim).filter(|value| !value.is_empty()) {
        builder = builder.proxy(
            reqwest::Proxy::all(proxy_url)
                .with_context(|| format!("invalid proxy URL '{proxy_url}'"))?,
        );
    }
    builder.build().context("failed to initialize HTTP client")
}

pub async fn check_latest(
    http: &reqwest::Client,
    github_token: Option<&str>,
    mirror: Option<&str>,
) -> Result<UpdateCheckResult> {
    let (target, ext) = current_target()?;
    let repo = update_repo();
    let api_url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let cached = release_cache()
        .lock()
        .ok()
        .and_then(|guard| guard.clone())
        .filter(|entry| entry.repo == repo);

    let mut request = http
        .get(&api_url)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json");
    if let Some(entry) = &cached {
        request = request.header(reqwest::header::IF_NONE_MATCH, &entry.etag);
    }
    if let Some(token) = github_token.map(str::trim).filter(|value| !value.is_empty()) {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .with_context(|| format!("failed to query GitHub Releases ({api_url})"))?;
    let status = response.status();
    let release = if status == reqwest::StatusCode::NOT_MODIFIED {
        cached
            .map(|entry| entry.release)
            .ok_or_else(|| anyhow!("GitHub Releases API returned 304 without cached release"))?
    } else if status.is_success() {
        let etag = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .map(ToString::to_string);
        let payload: GitHubReleasePayload = response
            .json()
            .await
            .context("failed to decode GitHub release metadata")?;
        if let Some(etag) = etag {
            if let Ok(mut guard) = release_cache().lock() {
                *guard = Some(CachedReleaseEntry {
                    repo: repo.clone(),
                    etag,
                    release: payload.clone(),
                });
            }
        }
        payload
    } else {
        let body = response.text().await.unwrap_or_default();
        bail!("GitHub Releases API returned {status}: {}", body.trim());
    };

    let latest_version = release.tag_name.trim().trim_start_matches(['v', 'V']).to_string();
    let expected_asset = format!("wasmline-ui-{}-{target}.{ext}", release.tag_name.trim());
    let expected_checksum = format!("{expected_asset}.sha256");

    let asset = release
        .assets
        .iter()
        .find(|item| item.name == expected_asset)
        .ok_or_else(|| {
            anyhow!(
                "release {} does not contain asset '{}'",
                release.tag_name,
                expected_asset
            )
        })?;
    let checksum_asset = release
        .assets
        .iter()
        .find(|item| item.name == expected_checksum || item.name == "SHA256SUMS");

    let download_url = apply_mirror(&asset.browser_download_url, mirror)?;
    let checksum_url = match checksum_asset {
        Some(item) => Some(apply_mirror(&item.browser_download_url, mirror)?),
        None => None,
    };

    let install_path = std::env::current_exe()
        .and_then(|path| path.canonicalize().or(Ok(path)))
        .unwrap_or_else(|_| PathBuf::from("wasmline-ui"));
    let can_self_replace = install_path
        .parent()
        .map(is_dir_writable)
        .unwrap_or(false);
    let managed_by_package_manager = is_system_managed_path(&install_path);
    let package_manager_command = if managed_by_package_manager {
        detect_package_manager_upgrade_command(&install_path)
    } else {
        None
    };
    let suggested_user_path = user_install_path().map(|path| path.to_string_lossy().to_string());

    Ok(UpdateCheckResult {
        current_version: CURRENT_VERSION.to_string(),
        update_available: is_newer_version(&latest_version, CURRENT_VERSION),
        latest_version,
        tag_name: release.tag_name,
        published_at: release.published_at,
        release_url: release.html_url,
        release_notes: release.body.unwrap_or_default(),
        target: target.to_string(),
        asset_name: asset.name.clone(),
        download_url,
        checksum_url,
        asset_size: asset.size,
        install_path: install_path.to_string_lossy().to_string(),
        can_self_replace,
        managed_by_package_manager,
        package_manager_command,
        suggested_user_path,
    })
}

fn detect_package_manager_upgrade_command(install_path: &Path) -> Option<String> {
    let text = install_path.to_string_lossy();
    if text.contains("/Cellar/") || text.starts_with("/opt/homebrew/") {
        return Some("brew upgrade wasmline-ui".into());
    }
    if Path::new("/etc/arch-release").exists() {
        return Some("yay -Syu wasmline-ui-bin".into());
    }
    None
}

fn extract_binary_from_archive(archive_path: &Path, ext: &str, dest_binary: &Path) -> Result<()> {
    let expected_name = if cfg!(windows) {
        "wasmline-ui.exe"
    } else {
        "wasmline-ui"
    };
    match ext {
        "tar.gz" => {
            let file = std::fs::File::open(archive_path)?;
            let decoder = flate2::read::GzDecoder::new(file);
            let mut archive = tar::Archive::new(decoder);
            for entry in archive.entries()? {
                let mut entry = entry?;
                let path = entry.path()?;
                if path.file_name().and_then(|name| name.to_str()) == Some(expected_name) {
                    let mut out = std::fs::File::create(dest_binary)?;
                    std::io::copy(&mut entry, &mut out)?;
                    return Ok(());
                }
            }
            bail!("archive did not contain '{expected_name}'");
        }
        "zip" => {
            let file = std::fs::File::open(archive_path)?;
            let mut zip = zip::ZipArchive::new(file)?;
            for index in 0..zip.len() {
                let mut entry = zip.by_index(index)?;
                let Some(enclosed) = entry.enclosed_name() else {
                    continue;
                };
                if enclosed.file_name().and_then(|name| name.to_str()) == Some(expected_name) {
                    let mut out = std::fs::File::create(dest_binary)?;
                    std::io::copy(&mut entry, &mut out)?;
                    return Ok(());
                }
            }
            bail!("zip archive did not contain '{expected_name}'");
        }
        other => bail!("unsupported release archive extension '{other}'"),
    }
}

fn set_executable_permissions(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(path)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(path, perms)?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

fn verify_staged_binary(staged: &Path) -> Result<String> {
    let output = ProcessCommand::new(staged)
        .arg("--version")
        .output()
        .with_context(|| format!("failed to verify downloaded binary {}", staged.display()))?;
    if !output.status.success() {
        bail!(
            "downloaded binary failed --version check (exit {}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn replace_binary_atomically(staged: &Path, target: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        let backup = target.with_extension("exe.old");
        let _ = std::fs::remove_file(&backup);
        if target.exists() {
            std::fs::rename(target, &backup).with_context(|| {
                format!(
                    "failed to move existing binary {} aside before replacement",
                    target.display()
                )
            })?;
        }
        if let Err(err) = std::fs::rename(staged, target) {
            let _ = std::fs::rename(&backup, target);
            return Err(err).with_context(|| {
                format!("failed to install new binary into {}", target.display())
            });
        }
        let _ = std::fs::remove_file(&backup);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(staged, target)
            .with_context(|| format!("failed to replace binary at {}", target.display()))
    }
}

pub async fn download_and_install(
    http: &reqwest::Client,
    github_token: Option<&str>,
    mirror: Option<&str>,
    force: bool,
    target_path_override: Option<PathBuf>,
    install_to_user: bool,
) -> Result<ApplyUpdateResult> {
    download_and_install_with_progress(
        http,
        github_token,
        mirror,
        force,
        target_path_override,
        install_to_user,
        None,
        None,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn download_and_install_with_progress(
    http: &reqwest::Client,
    github_token: Option<&str>,
    mirror: Option<&str>,
    force: bool,
    target_path_override: Option<PathBuf>,
    install_to_user: bool,
    progress_slot: Option<Arc<tokio::sync::Mutex<UpdateTaskProgress>>>,
    cancel_flag: Option<Arc<AtomicBool>>,
) -> Result<ApplyUpdateResult> {
    let info = check_latest(http, github_token, mirror).await?;
    let target_path = if let Some(explicit) = target_path_override {
        explicit
    } else if install_to_user {
        user_install_path().ok_or_else(|| anyhow!("cannot determine user bin directory (HOME not set)"))?
    } else {
        PathBuf::from(&info.install_path)
    };

    if !info.update_available && !force && !install_to_user {
        return Ok(ApplyUpdateResult {
            updated: false,
            previous_version: info.current_version.clone(),
            new_version: info.latest_version.clone(),
            tag_name: info.tag_name,
            install_path: target_path.to_string_lossy().to_string(),
            checksum_verified: false,
            restarting: false,
            restarted_service: false,
            message: format!("already up to date (v{})", info.current_version),
        });
    }

    let parent_dir = target_path
        .parent()
        .ok_or_else(|| anyhow!("invalid target binary path {}", target_path.display()))?;
    if !parent_dir.exists() {
        std::fs::create_dir_all(parent_dir)
            .with_context(|| format!("failed to create directory {}", parent_dir.display()))?;
    }
    if !is_dir_writable(parent_dir) {
        let user_hint = user_install_path()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "~/.local/bin/wasmline-ui".to_string());
        bail!(
            "cannot write to {} (current binary is likely managed by a system package manager). Run `wasmline-ui update --user` to install a self-updatable binary to {} (then remove the system package if shadowed), or run with elevated privileges.",
            target_path.display(),
            user_hint
        );
    }

    if let Some(slot) = &progress_slot {
        let mut guard = slot.lock().await;
        guard.status = "downloading".into();
        guard.version = info.latest_version.clone();
        guard.asset_name = info.asset_name.clone();
        guard.total_bytes = info.asset_size;
        guard.downloaded_bytes = 0;
        guard.speed_bytes_per_sec = 0;
        guard.percent = Some(0.0);
        guard.install_path = Some(target_path.to_string_lossy().to_string());
        guard.message = format!("Downloading {}", info.asset_name);
    }

    let (_, ext) = current_target()?;
    let download_response = http
        .get(&info.download_url)
        .send()
        .await
        .with_context(|| format!("failed to download {}", info.download_url))?;
    if !download_response.status().is_success() {
        bail!(
            "failed to download release asset ({}): HTTP {}",
            info.asset_name,
            download_response.status()
        );
    }

    let total_bytes = download_response.content_length().or(info.asset_size);
    let work_id = uuid::Uuid::new_v4();
    let temp_archive = std::env::temp_dir().join(format!("wasmline-ui-update-{work_id}.{ext}"));
    let mut temp_file = tokio::fs::File::create(&temp_archive)
        .await
        .with_context(|| format!("failed to create temp archive {}", temp_archive.display()))?;
    let mut hasher = Sha256::new();
    let mut downloaded_total: u64 = 0;
    let mut stream = download_response.bytes_stream();
    let started_dl = std::time::Instant::now();
    let mut last_tick = started_dl;
    let mut bytes_since_tick: u64 = 0;
    let mut smoothed_speed: f64 = 0.0;

    let stream_outcome: Result<()> = async {
        use tokio::io::AsyncWriteExt;
        while let Some(chunk) = stream.next().await {
            if cancel_flag
                .as_ref()
                .map(|flag| flag.load(Ordering::SeqCst))
                .unwrap_or(false)
            {
                bail!("update download cancelled by user");
            }
            let chunk = chunk.context("failed while streaming release archive")?;
            hasher.update(&chunk);
            temp_file
                .write_all(&chunk)
                .await
                .context("failed writing release archive chunk")?;
            downloaded_total = downloaded_total.saturating_add(chunk.len() as u64);
            bytes_since_tick += chunk.len() as u64;

            let now = std::time::Instant::now();
            let dt = now.duration_since(last_tick).as_secs_f64();
            if dt >= 0.12
                || total_bytes
                    .map(|total| downloaded_total >= total)
                    .unwrap_or(false)
            {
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
                if let Some(slot) = &progress_slot {
                    let pct = total_bytes
                        .filter(|&t| t > 0)
                        .map(|t| ((downloaded_total as f64 / t as f64) * 100.0).min(100.0));
                    let mut guard = slot.lock().await;
                    guard.downloaded_bytes = downloaded_total;
                    guard.total_bytes = total_bytes;
                    guard.speed_bytes_per_sec = smoothed_speed.round().max(0.0) as u64;
                    guard.percent = pct;
                }
            }
        }
        temp_file.flush().await?;
        Ok(())
    }
    .await;
    drop(temp_file);
    if let Err(err) = stream_outcome {
        let _ = std::fs::remove_file(&temp_archive);
        return Err(err);
    }

    if downloaded_total == 0 {
        let _ = std::fs::remove_file(&temp_archive);
        bail!("downloaded release archive is empty");
    }

    if let Some(slot) = &progress_slot {
        let mut guard = slot.lock().await;
        guard.status = "verifying".into();
        guard.downloaded_bytes = downloaded_total;
        guard.total_bytes = total_bytes.or(Some(downloaded_total));
        guard.percent = Some(100.0);
        guard.speed_bytes_per_sec = 0;
        guard.message = "Verifying SHA-256 checksum…".into();
    }

    let actual_sha256 = hex::encode(hasher.finalize());
    let mut checksum_verified = false;
    if let Some(checksum_url) = &info.checksum_url {
        let checksum_resp = http
            .get(checksum_url)
            .send()
            .await
            .with_context(|| format!("failed to download checksum file {checksum_url}"))?;
        if !checksum_resp.status().is_success() {
            let _ = std::fs::remove_file(&temp_archive);
            bail!(
                "failed to fetch checksum asset ({checksum_url}): HTTP {}",
                checksum_resp.status()
            );
        }
        let checksum_text = checksum_resp.text().await.unwrap_or_default();
        let expected = parse_sha256_file(&checksum_text, &info.asset_name).ok_or_else(|| {
            let _ = std::fs::remove_file(&temp_archive);
            anyhow!("could not parse SHA-256 checksum for {}", info.asset_name)
        })?;
        if actual_sha256 != expected {
            let _ = std::fs::remove_file(&temp_archive);
            bail!(
                "SHA-256 mismatch for {}: expected {expected}, got {actual_sha256}",
                info.asset_name
            );
        }
        checksum_verified = true;
    }

    if cancel_flag
        .as_ref()
        .map(|flag| flag.load(Ordering::SeqCst))
        .unwrap_or(false)
    {
        let _ = std::fs::remove_file(&temp_archive);
        bail!("update download cancelled by user");
    }

    if let Some(slot) = &progress_slot {
        let mut guard = slot.lock().await;
        guard.status = "installing".into();
        guard.message = format!("Installing to {}…", target_path.display());
    }

    let staged_binary = parent_dir.join(format!(
        ".wasmline-ui.new-{work_id}{}",
        if cfg!(windows) { ".exe" } else { "" }
    ));

    let install_outcome = (|| -> Result<()> {
        extract_binary_from_archive(&temp_archive, ext, &staged_binary)?;
        set_executable_permissions(&staged_binary)?;
        let _version_output = verify_staged_binary(&staged_binary)?;
        replace_binary_atomically(&staged_binary, &target_path)?;
        Ok(())
    })();

    let _ = std::fs::remove_file(&temp_archive);
    if install_outcome.is_err() {
        let _ = std::fs::remove_file(&staged_binary);
    }
    install_outcome?;

    Ok(ApplyUpdateResult {
        updated: true,
        previous_version: info.current_version,
        new_version: info.latest_version.clone(),
        tag_name: info.tag_name,
        install_path: target_path.to_string_lossy().to_string(),
        checksum_verified,
        restarting: false,
        restarted_service: false,
        message: format!("updated wasmline-ui to v{}", info.latest_version),
    })
}

pub async fn run_cli_update(args: UpdateArgs) -> Result<()> {
    let http = build_http_client(args.proxy.as_deref())?;
    let token = args.github_token.as_deref();
    let mirror = args.mirror.as_deref();

    if matches!(args.action, Some(UpdateAction::Check)) {
        let info = check_latest(&http, token, mirror).await?;
        if args.json {
            println!("{}", serde_json::to_string_pretty(&info)?);
        } else if info.update_available {
            println!(
                "update available: v{} -> v{} ({})\nasset: {}\nrelease: {}",
                info.current_version,
                info.latest_version,
                info.target,
                info.asset_name,
                info.release_url
            );
            if !info.can_self_replace {
                println!(
                    "note: {} is not writable; run `wasmline-ui update --user` to install a self-updatable copy to {}",
                    info.install_path,
                    info.suggested_user_path
                        .as_deref()
                        .unwrap_or("~/.local/bin/wasmline-ui")
                );
            }
        } else {
            println!("wasmline-ui v{} is already up to date", info.current_version);
        }
        return Ok(());
    }

    let mut result = download_and_install(
        &http,
        token,
        mirror,
        args.force,
        args.to.clone(),
        args.user,
    )
    .await?;

    if result.updated {
        let _ = crate::daemon::update_unit_executable_if_installed(Path::new(&result.install_path));
    }

    if result.updated && !args.no_restart {
        if let Ok(restarted) = crate::daemon::restart_if_active() {
            result.restarted_service = restarted;
        }
    }

    if args.json {
        println!("{}", serde_json::to_string_pretty(&result)?);
        return Ok(());
    }

    if !result.updated {
        println!("{}", result.message);
        return Ok(());
    }

    println!(
        "installed wasmline-ui v{} -> {}{}",
        result.new_version,
        result.install_path,
        if result.checksum_verified {
            " (SHA-256 verified)"
        } else {
            ""
        }
    );
    if result.restarted_service {
        println!("restarted user service wasmline-ui");
    }
    if args.user {
        #[cfg(target_os = "linux")]
        if Path::new("/usr/bin/wasmline-ui").exists() {
            println!(
                "note: /usr/bin/wasmline-ui still exists. Ensure ~/.local/bin precedes /usr/bin in PATH, or remove the AUR package once (`sudo pacman -R wasmline-ui-bin`) so future `wasmline-ui update` and Web UI updates take effect directly."
            );
        }
    }
    Ok(())
}

fn build_restart_args(
    raw_args: &[std::ffi::OsString],
    override_endpoint: Option<(&str, u16)>,
) -> Vec<std::ffi::OsString> {
    let mut next_args: Vec<std::ffi::OsString> = Vec::with_capacity(raw_args.len() + 4);
    let is_web = raw_args
        .first()
        .and_then(|value| value.to_str())
        .map(|value| value == "web")
        .unwrap_or(false);

    let mut has_no_open = false;
    let mut i = 0;
    while i < raw_args.len() {
        let arg = &raw_args[i];
        let arg_str = arg.to_str().unwrap_or("");
        if arg_str == "--open" {
            i += 1;
            continue;
        }
        if arg_str == "--no-open" {
            has_no_open = true;
            next_args.push(arg.clone());
            i += 1;
            continue;
        }
        if override_endpoint.is_some() {
            if matches!(arg_str, "--host" | "--port" | "--addr") {
                i += 2;
                continue;
            }
            if arg_str.starts_with("--host=")
                || arg_str.starts_with("--port=")
                || arg_str.starts_with("--addr=")
                || arg_str == "--lan"
            {
                i += 1;
                continue;
            }
        }
        next_args.push(arg.clone());
        i += 1;
    }

    if let Some((host, port)) = override_endpoint {
        if is_web {
            let formatted = if host.contains(':') && !host.starts_with('[') {
                format!("[{host}]:{port}")
            } else {
                format!("{host}:{port}")
            };
            next_args.push(std::ffi::OsString::from("--addr"));
            next_args.push(std::ffi::OsString::from(formatted));
        } else {
            next_args.push(std::ffi::OsString::from("--host"));
            next_args.push(std::ffi::OsString::from(host));
            next_args.push(std::ffi::OsString::from("--port"));
            next_args.push(std::ffi::OsString::from(port.to_string()));
        }
    }

    if is_web && !has_no_open {
        next_args.push(std::ffi::OsString::from("--no-open"));
    }
    next_args
}

/// Re-exec the current (or updated/migrated) binary in place after graceful HTTP shutdown.
#[cfg(unix)]
pub fn exec_restart_current_process(
    override_exe: Option<&Path>,
    override_endpoint: Option<(&str, u16)>,
) -> Result<()> {
    use std::os::unix::process::CommandExt;

    let exe = match override_exe {
        Some(path) => path.to_path_buf(),
        None => std::env::current_exe().context("cannot determine current executable for restart")?,
    };
    let raw_args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let next_args = build_restart_args(&raw_args, override_endpoint);

    let err = ProcessCommand::new(&exe).args(&next_args).exec();
    Err(err).with_context(|| format!("failed to exec {}", exe.display()))
}

#[cfg(not(unix))]
pub fn exec_restart_current_process(
    override_exe: Option<&Path>,
    override_endpoint: Option<(&str, u16)>,
) -> Result<()> {
    let exe = match override_exe {
        Some(path) => path.to_path_buf(),
        None => std::env::current_exe().context("cannot determine current executable for restart")?,
    };
    let raw_args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let next_args = build_restart_args(&raw_args, override_endpoint);
    ProcessCommand::new(&exe)
        .args(&next_args)
        .spawn()
        .with_context(|| format!("failed to spawn {}", exe.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn compares_semver_versions_correctly() {
        assert!(is_newer_version("v0.1.4", "0.1.3"));
        assert!(is_newer_version("0.2.0", "0.1.9"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(is_newer_version("0.1.4", "0.1.4-rc1"));
        assert!(!is_newer_version("0.1.3", "0.1.3"));
        assert!(!is_newer_version("v0.1.2", "0.1.3"));
        assert!(!is_newer_version("0.1.4-rc1", "0.1.4"));
    }

    #[test]
    fn rewrites_restart_arguments_for_web_and_serve_modes() {
        let web_raw: Vec<std::ffi::OsString> = ["web", "--addr", "127.0.0.1:8787", "--lan"]
            .into_iter()
            .map(Into::into)
            .collect();
        let web_next = build_restart_args(&web_raw, Some(("0.0.0.0", 9090)));
        assert_eq!(
            web_next,
            vec!["web", "--addr", "0.0.0.0:9090", "--no-open"]
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        );

        let serve_raw: Vec<std::ffi::OsString> =
            ["serve", "--host=127.0.0.1", "--port", "8787", "--open"]
                .into_iter()
                .map(Into::into)
                .collect();
        let serve_next = build_restart_args(&serve_raw, Some(("127.0.0.1", 8888)));
        assert_eq!(
            serve_next,
            vec!["serve", "--host", "127.0.0.1", "--port", "8888"]
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn normalizes_mirror_prefix_and_rejects_invalid_schemes() {
        let url = "https://github.com/wasm-dev/wasmline-ui/releases/download/v0.1.4/wasmline-ui.tar.gz";
        assert_eq!(apply_mirror(url, None).unwrap(), url);
        assert_eq!(apply_mirror(url, Some("   ")).unwrap(), url);
        assert_eq!(
            apply_mirror(url, Some("https://ghfast.top/")).unwrap(),
            format!("https://ghfast.top/{url}")
        );
        assert_eq!(
            apply_mirror(url, Some("https://ghfast.top")).unwrap(),
            format!("https://ghfast.top/{url}")
        );
        assert!(apply_mirror(url, Some("ftp://bad.example")).is_err());
    }

    #[test]
    fn parses_sha256sum_files_for_matching_asset() {
        let digest = "a".repeat(64);
        let other = "b".repeat(64);
        let content = format!(
            "{other}  other-file.tar.gz\n{digest}  wasmline-ui-v0.1.4-x86_64-unknown-linux-gnu.tar.gz\n"
        );
        assert_eq!(
            parse_sha256_file(&content, "wasmline-ui-v0.1.4-x86_64-unknown-linux-gnu.tar.gz"),
            Some(digest.clone())
        );
        assert_eq!(parse_sha256_file(&format!("{digest}\n"), "anything.tar.gz"), Some(digest));
        assert_eq!(parse_sha256_file("not-a-digest  file.tar.gz", "file.tar.gz"), None);
    }

    #[test]
    fn extracts_binary_from_tar_gz_and_replaces_target_atomically() {
        let dir = std::env::temp_dir().join(format!("wasmline-ui-update-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let archive_path = dir.join("release.tar.gz");
        {
            let file = std::fs::File::create(&archive_path).unwrap();
            let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            let mut builder = tar::Builder::new(encoder);
            let payload = b"#!/bin/sh\necho wasmline-ui 9.9.9\n";
            let mut header = tar::Header::new_gnu();
            header.set_size(payload.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            let bin_name = if cfg!(windows) { "wasmline-ui.exe" } else { "wasmline-ui" };
            builder.append_data(&mut header, bin_name, &payload[..]).unwrap();
            builder.into_inner().unwrap().finish().unwrap();
        }
        let target = dir.join("wasmline-ui");
        std::fs::write(&target, b"old-binary").unwrap();
        let staged = dir.join(".wasmline-ui.staged");
        extract_binary_from_archive(&archive_path, "tar.gz", &staged).unwrap();
        replace_binary_atomically(&staged, &target).unwrap();
        let mut updated = Vec::new();
        std::fs::File::open(&target).unwrap().read_to_end(&mut updated).unwrap();
        assert!(updated.starts_with(b"#!/bin/sh"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
