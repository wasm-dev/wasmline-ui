use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(
    name = "wasmline-ui",
    version,
    about = "wasmline-ui — AOT build, compatibility matrix, manifest and wasm analysis platform"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Serve the embedded web UI on this host (no subcommand defaults to serve)
    #[command(flatten)]
    pub serve: ServeArgs,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    /// Open/serve the embedded web UI and API, opening the browser unless --no-open
    Web(WebArgs),
    /// Serve the embedded web UI and API in the foreground
    Serve(ServeArgs),
    /// Manage the user-level background service
    Daemon(DaemonArgs),
    /// Check whether the local server is reachable
    Status(StatusArgs),
}

#[derive(Args, Debug, Clone, Default)]
pub struct CommonArgs {
    /// Default wasmline home (~/.wasmline)
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
    /// UI data directory (default <wasmline-home>/ui)
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    /// Compiler cache directory (default <wasmline-home>/toolchains/wasmtime/compiler-assets)
    #[arg(long)]
    pub cache_dir: Option<PathBuf>,
    /// Require Authorization: Bearer <token>
    #[arg(long, env = "WASMLINE_UI_TOKEN")]
    pub token: Option<String>,
    /// Ed25519 signing key hex (32-byte seed or 64-byte key pair)
    #[arg(long, env = "WASMLINE_UI_SIGNING_KEY")]
    pub signing_key: Option<String>,
    /// Comma-separated Ed25519 public keys trusted for manifest verification
    #[arg(long, env = "WASMLINE_UI_TRUSTED_KEYS", value_delimiter = ',')]
    pub trusted_keys: Vec<String>,
    /// Disable compiler downloads and network access
    #[arg(long, env = "WASMLINE_UI_OFFLINE")]
    pub offline: bool,
    /// Compiler asset buildHost (default detected from the current host)
    #[arg(long, env = "WASMLINE_UI_BUILD_HOST")]
    pub build_host: Option<String>,
    /// GitHub token for private repositories / higher API limits
    #[arg(long, env = "WASMLINE_UI_GITHUB_TOKEN")]
    pub github_token: Option<String>,
    /// Maximum upload size in bytes (default 256 MiB)
    #[arg(long, default_value_t = 256 * 1024 * 1024)]
    pub max_upload_bytes: usize,
    /// Maximum concurrent build jobs (default 2)
    #[arg(long, default_value_t = 2)]
    pub max_concurrent_jobs: usize,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ServeArgs {
    /// Listen host (default 127.0.0.1)
    #[arg(long, env = "WASMLINE_UI_HOST", default_value = "127.0.0.1")]
    pub host: String,
    /// Listen port (default 8787)
    #[arg(long, env = "WASMLINE_UI_PORT", default_value_t = 8787)]
    pub port: u16,
    /// Open the browser after the server starts
    #[arg(long)]
    pub open: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args, Debug, Clone)]
pub struct WebArgs {
    /// Listen address, e.g. 127.0.0.1:8787
    #[arg(long, value_name = "HOST:PORT", default_value = "127.0.0.1:8787")]
    pub addr: String,
    /// Bind all interfaces (0.0.0.0) instead of localhost
    #[arg(long)]
    pub lan: bool,
    /// Do not open the browser
    #[arg(long)]
    pub no_open: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args, Debug, Clone)]
pub struct DaemonArgs {
    #[command(subcommand)]
    pub action: DaemonAction,
}

#[derive(Subcommand, Debug, Clone)]
pub enum DaemonAction {
    /// Install and start the user service
    Install(ServiceOptions),
    /// Stop and remove the user service
    Uninstall,
    /// Start the installed user service
    Start,
    /// Stop the installed user service
    Stop,
    /// Restart the installed user service
    Restart,
    /// Show the user service status
    Status,
}

#[derive(Args, Debug, Clone)]
pub struct ServiceOptions {
    /// Listen host for the service (default 127.0.0.1)
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    /// Listen port for the service (default 8787)
    #[arg(long, default_value_t = 8787)]
    pub port: u16,
    /// Default wasmline home passed to the service
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct StatusArgs {
    /// Server address to probe
    #[arg(long, default_value = "127.0.0.1:8787")]
    pub addr: String,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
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
