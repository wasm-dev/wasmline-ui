//! Runtime configuration and persisted LAN-token handling; CLI declarations are separate.

mod cli;
pub use cli::*;

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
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
}

fn default_home() -> PathBuf {
    std::env::var_os("WASMLINE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".wasmline")))
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".wasmline")))
        .unwrap_or_else(|| PathBuf::from(".wasmline"))
}

impl Config {
    pub fn from_serve(args: ServeArgs) -> Self {
        Self::from_parts(&args.host, args.port, args.open, args.common)
    }

    pub fn from_web(args: WebArgs) -> Result<(Self, bool), String> {
        let raw = args.addr.trim();
        let (mut host, port) = match raw.rsplit_once(':') {
            Some((host, port)) => {
                let port = port
                    .parse::<u16>()
                    .map_err(|_| format!("invalid --addr port in '{raw}'"))?;
                (host.trim_matches(['[', ']']).to_string(), port)
            }
            None => (raw.to_string(), 8787),
        };
        if host.is_empty() {
            host = "127.0.0.1".into();
        }
        if args.lan && matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
            host = "0.0.0.0".into();
        }
        let mut common = args.common;
        let mut generated_token = false;
        if args.lan && common.token.as_deref().map(|value| value.trim().is_empty()).unwrap_or(true) {
            let home = common
                .wasmline_home
                .clone()
                .unwrap_or_else(default_home);
            let data_dir = common.data_dir.clone().unwrap_or_else(|| home.join("ui"));
            std::fs::create_dir_all(&data_dir)
                .map_err(|error| format!("unable to create data dir: {error}"))?;
            let token_path = data_dir.join("web.token");
            let token = match std::fs::read_to_string(&token_path) {
                Ok(existing) if existing.trim().len() >= 16 => existing.trim().to_string(),
                _ => {
                    let generated = uuid::Uuid::new_v4().simple().to_string();
                    std::fs::write(&token_path, format!("{generated}\n"))
                        .map_err(|error| format!("unable to write {}: {error}", token_path.display()))?;
                    generated
                }
            };
            common.token = Some(token);
            generated_token = true;
        }
        let config = Self::from_parts(&host, port, !args.no_open, common);
        Ok((config, generated_token))
    }

    fn from_parts(host: &str, port: u16, open: bool, common: CommonArgs) -> Self {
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
