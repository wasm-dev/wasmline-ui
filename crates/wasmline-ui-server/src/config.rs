//! Runtime configuration, persisted listen endpoint (server.json), and LAN-token handling.

mod cli;
pub use cli::*;

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 3475;
pub const FALLBACK_PORTS: &[u16] = &[3476, 3477, 3478, 3479, 3480, 8787];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PersistedServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeEndpointInfo {
    pub pid: u32,
    pub host: String,
    pub port: u16,
    pub url: String,
    pub version: String,
    pub started_at: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub requested_port: u16,
    pub port_explicit: bool,
    pub wasmline_home: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub artifacts_dir: PathBuf,
    pub jobs_dir: PathBuf,
    pub packages_dir: PathBuf,
    pub db_path: PathBuf,
    pub auth_token: Option<String>,
    pub signing_key: Option<String>,
    pub trusted_public_keys: Vec<String>,
    pub offline: bool,
    pub build_host: String,
    pub github_token: Option<String>,
    pub open: bool,
    pub max_upload_bytes: usize,
    pub max_concurrent_jobs: usize,
    pub compile_timeout_secs: u64,
}

pub fn default_home() -> PathBuf {
    std::env::var_os("WASMLINE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".wasmline")))
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".wasmline")))
        .unwrap_or_else(|| PathBuf::from(".wasmline"))
}

pub fn default_data_dir() -> PathBuf {
    default_home().join("ui")
}

pub fn server_config_path(data_dir: &Path) -> PathBuf {
    data_dir.join("server.json")
}

pub fn runtime_info_path(data_dir: &Path) -> PathBuf {
    data_dir.join("runtime.json")
}

pub fn normalize_host(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_matches(['[', ']']);
    if trimmed.is_empty() {
        return Err("listen host cannot be empty".into());
    }
    if trimmed.eq_ignore_ascii_case("localhost") {
        return Ok("127.0.0.1".into());
    }
    let test_addr = if trimmed.contains(':') {
        format!("[{trimmed}]:8787")
    } else {
        format!("{trimmed}:8787")
    };
    test_addr
        .parse::<SocketAddr>()
        .map_err(|_| format!("invalid listen host '{raw}'; use an IP address like 127.0.0.1, 0.0.0.0, ::1, or localhost"))?;
    Ok(trimmed.to_string())
}

pub fn validate_listen_endpoint(host: &str, port: u16) -> Result<(String, u16, SocketAddr), String> {
    if port == 0 {
        return Err("listen port must be between 1 and 65535".into());
    }
    let normalized = normalize_host(host)?;
    let addr_str = if normalized.contains(':') {
        format!("[{normalized}]:{port}")
    } else {
        format!("{normalized}:{port}")
    };
    let socket = addr_str
        .parse::<SocketAddr>()
        .map_err(|_| format!("invalid listen address '{addr_str}'"))?;
    Ok((normalized, port, socket))
}

pub fn load_persisted_server_config(data_dir: &Path) -> Option<PersistedServerConfig> {
    let path = server_config_path(data_dir);
    let raw = std::fs::read_to_string(path).ok()?;
    let parsed: PersistedServerConfig = serde_json::from_str(&raw).ok()?;
    let (host, port, _) = validate_listen_endpoint(&parsed.host, parsed.port).ok()?;
    Some(PersistedServerConfig { host, port })
}

pub fn save_persisted_server_config(
    data_dir: &Path,
    host: &str,
    port: u16,
) -> Result<PersistedServerConfig, String> {
    let (normalized_host, valid_port, _) = validate_listen_endpoint(host, port)?;
    std::fs::create_dir_all(data_dir)
        .map_err(|error| format!("unable to create data dir {}: {error}", data_dir.display()))?;
    let entry = PersistedServerConfig {
        host: normalized_host,
        port: valid_port,
    };
    let path = server_config_path(data_dir);
    let json = serde_json::to_string_pretty(&entry)
        .map_err(|error| format!("unable to serialize server config: {error}"))?;
    std::fs::write(&path, format!("{json}\n"))
        .map_err(|error| format!("unable to write {}: {error}", path.display()))?;
    Ok(entry)
}

pub fn load_runtime_endpoint(data_dir: &Path) -> Option<RuntimeEndpointInfo> {
    let raw = std::fs::read_to_string(runtime_info_path(data_dir)).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn discover_default_addr() -> String {
    let data_dir = default_data_dir();
    if let Some(runtime) = load_runtime_endpoint(&data_dir) {
        let host = match runtime.host.as_str() {
            "0.0.0.0" => "127.0.0.1",
            "::" => "[::1]",
            other => other,
        };
        return if host.contains(':') && !host.starts_with('[') {
            format!("[{host}]:{}", runtime.port)
        } else {
            format!("{host}:{}", runtime.port)
        };
    }
    if let Some(saved) = load_persisted_server_config(&data_dir) {
        let host = match saved.host.as_str() {
            "0.0.0.0" => "127.0.0.1",
            "::" => "[::1]",
            other => other,
        };
        return if host.contains(':') && !host.starts_with('[') {
            format!("[{host}]:{}", saved.port)
        } else {
            format!("{host}:{}", saved.port)
        };
    }
    format!("{DEFAULT_HOST}:{DEFAULT_PORT}")
}

impl Config {
    pub fn from_serve(args: ServeArgs) -> Self {
        let home = args.common.wasmline_home.clone().unwrap_or_else(default_home);
        let data_dir = args.common.data_dir.clone().unwrap_or_else(|| home.join("ui"));
        let saved = load_persisted_server_config(&data_dir);
        let host = args
            .host
            .or_else(|| saved.as_ref().map(|item| item.host.clone()))
            .unwrap_or_else(|| DEFAULT_HOST.to_string());
        let port_explicit = args.port.is_some();
        let port = args
            .port
            .or_else(|| saved.as_ref().map(|item| item.port))
            .unwrap_or(DEFAULT_PORT);
        Self::from_parts(&host, port, port_explicit, args.open, args.common)
    }

    pub fn from_web(args: WebArgs) -> Result<(Self, bool), String> {
        let home = args.common.wasmline_home.clone().unwrap_or_else(default_home);
        let data_dir = args.common.data_dir.clone().unwrap_or_else(|| home.join("ui"));
        let saved = load_persisted_server_config(&data_dir);

        let mut port_explicit = false;
        let (mut host, port) = match args.addr.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            Some(raw) => match raw.rsplit_once(':') {
                Some((host, port)) => {
                    let port = port
                        .parse::<u16>()
                        .map_err(|_| format!("invalid --addr port in '{raw}'"))?;
                    port_explicit = true;
                    (host.trim_matches(['[', ']']).to_string(), port)
                }
                None => (
                    raw.to_string(),
                    saved.as_ref().map(|item| item.port).unwrap_or(DEFAULT_PORT),
                ),
            },
            None => (
                saved
                    .as_ref()
                    .map(|item| item.host.clone())
                    .unwrap_or_else(|| DEFAULT_HOST.to_string()),
                saved.as_ref().map(|item| item.port).unwrap_or(DEFAULT_PORT),
            ),
        };
        if host.is_empty() {
            host = DEFAULT_HOST.into();
        }
        if args.lan && matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
            host = "0.0.0.0".into();
        }
        let mut common = args.common;
        let mut generated_token = false;
        if args.lan && common.token.as_deref().map(|value| value.trim().is_empty()).unwrap_or(true) {
            std::fs::create_dir_all(&data_dir)
                .map_err(|error| format!("unable to create data dir: {error}"))?;
            let token_path = data_dir.join("web.token");
            let token = match std::fs::read_to_string(&token_path) {
                Ok(existing) if existing.trim().len() >= 16 => existing.trim().to_string(),
                _ => {
                    let generated = uuid::Uuid::new_v4().simple().to_string();
                    std::fs::write(&token_path, format!("{generated}\n"))
                        .map_err(|error| format!("unable to write {}: {error}", token_path.display()))?;
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(&token_path, std::fs::Permissions::from_mode(0o600));
                    }
                    generated
                }
            };
            common.token = Some(token);
            generated_token = true;
        }
        let config = Self::from_parts(&host, port, port_explicit, !args.no_open, common);
        Ok((config, generated_token))
    }

    fn from_parts(host: &str, port: u16, port_explicit: bool, open: bool, common: CommonArgs) -> Self {
        let wasmline_home = common.wasmline_home.unwrap_or_else(default_home);
        let data_dir = common.data_dir.unwrap_or_else(|| wasmline_home.join("ui"));
        let cache_dir = common
            .cache_dir
            .unwrap_or_else(|| wasmline_home.join("toolchains/wasmtime/compiler-assets"));
        let artifacts_dir = data_dir.join("artifacts");
        let jobs_dir = data_dir.join("jobs");
        let packages_dir = data_dir.join("packages");
        let db_path = data_dir.join("wasmline-ui.sqlite");
        let build_host = common
            .build_host
            .unwrap_or_else(wasmline_ui_core::compiler::detect_build_host);
        let trusted_public_keys = common
            .trusted_keys
            .into_iter()
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
            .collect();
        Self {
            host: host.to_string(),
            port,
            requested_port: port,
            port_explicit,
            wasmline_home,
            data_dir,
            cache_dir,
            artifacts_dir,
            jobs_dir,
            packages_dir,
            db_path,
            auth_token: common.token.filter(|value| !value.trim().is_empty()),
            signing_key: common.signing_key.filter(|value| !value.trim().is_empty()),
            trusted_public_keys,
            offline: common.offline,
            build_host,
            github_token: common.github_token.filter(|value| !value.trim().is_empty()),
            open,
            max_upload_bytes: common.max_upload_bytes,
            max_concurrent_jobs: common.max_concurrent_jobs,
            compile_timeout_secs: if common.compile_timeout_secs == 0 {
                600
            } else {
                common.compile_timeout_secs
            },
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        for directory in [
            &self.wasmline_home,
            &self.data_dir,
            &self.cache_dir,
            &self.artifacts_dir,
            &self.jobs_dir,
            &self.packages_dir,
        ] {
            std::fs::create_dir_all(directory)?;
        }
        Ok(())
    }
}
