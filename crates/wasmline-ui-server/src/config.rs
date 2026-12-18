use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "wasmline-ui", version, about = "wasmline-ui — AOT build, compatibility matrix, manifest and wasm analysis platform")]
pub struct Cli {
    #[arg(long, env = "WASMLINE_UI_HOST", default_value = "127.0.0.1")]
    pub host: String,
    #[arg(long, env = "WASMLINE_UI_PORT", default_value_t = 8787)]
    pub port: u16,
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long)]
    pub cache_dir: Option<PathBuf>,
    #[arg(long, env = "WASMLINE_UI_TOKEN")]
    pub token: Option<String>,
    #[arg(long, env = "WASMLINE_UI_SIGNING_KEY")]
    pub signing_key: Option<String>,
    #[arg(long, env = "WASMLINE_UI_TRUSTED_KEYS", value_delimiter = ',')]
    pub trusted_keys: Vec<String>,
    #[arg(long, env = "WASMLINE_UI_OFFLINE")]
    pub offline: bool,
    #[arg(long, env = "WASMLINE_UI_BUILD_HOST")]
    pub build_host: Option<String>,
    #[arg(long, env = "WASMLINE_UI_GITHUB_TOKEN")]
    pub github_token: Option<String>,
    #[arg(long)]
    pub open: bool,
    #[arg(long, default_value_t = 256 * 1024 * 1024)]
    pub max_upload_bytes: usize,
    #[arg(long, default_value_t = 2)]
    pub max_concurrent_jobs: usize,
}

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
    pub fn from_cli(cli: Cli) -> Self {
        let wasmline_home = cli.wasmline_home.unwrap_or_else(default_home);
        let data_dir = cli.data_dir.unwrap_or_else(|| wasmline_home.join("ui"));
        let cache_dir = cli.cache_dir.unwrap_or_else(|| wasmline_home.join("toolchains/wasmtime/compiler-assets"));
        let artifacts_dir = data_dir.join("artifacts");
        let jobs_dir = data_dir.join("jobs");
        let packages_dir = data_dir.join("packages");
        let db_path = data_dir.join("wasmline-ui.sqlite");
        let build_host = cli
            .build_host
            .unwrap_or_else(wasmline_ui_core::compiler::detect_build_host);
        let trusted_public_keys = cli
            .trusted_keys
            .into_iter()
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
            .collect();
        Self {
            host: cli.host,
            port: cli.port,
            wasmline_home,
            data_dir,
            cache_dir,
            artifacts_dir,
            jobs_dir,
            packages_dir,
            db_path,
            auth_token: cli.token.filter(|value| !value.trim().is_empty()),
            signing_key: cli.signing_key.filter(|value| !value.trim().is_empty()),
            trusted_public_keys,
            offline: cli.offline,
            build_host,
            github_token: cli.github_token.filter(|value| !value.trim().is_empty()),
            open: cli.open,
            max_upload_bytes: cli.max_upload_bytes,
            max_concurrent_jobs: cli.max_concurrent_jobs.max(1),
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
