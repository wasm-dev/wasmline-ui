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
    /// Check for or install the latest GitHub Release binary in place
    Update(UpdateArgs),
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
    /// Listen host (defaults to saved server.json or 127.0.0.1)
    #[arg(long, env = "WASMLINE_UI_HOST")]
    pub host: Option<String>,
    /// Listen port (defaults to saved server.json or 8787)
    #[arg(long, env = "WASMLINE_UI_PORT")]
    pub port: Option<u16>,
    /// Open the browser after the server starts
    #[arg(long)]
    pub open: bool,
    #[command(flatten)]
    pub common: CommonArgs,
}

#[derive(Args, Debug, Clone)]
pub struct WebArgs {
    /// Listen address, e.g. 127.0.0.1:8787 (defaults to saved server.json or 127.0.0.1:8787)
    #[arg(long, value_name = "HOST:PORT")]
    pub addr: Option<String>,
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
    /// Listen host for the service (defaults to saved server.json or 127.0.0.1)
    #[arg(long)]
    pub host: Option<String>,
    /// Listen port for the service (defaults to saved server.json or 8787)
    #[arg(long)]
    pub port: Option<u16>,
    /// Default wasmline home passed to the service
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct StatusArgs {
    /// Server address to probe (auto-discovers from runtime.json / server.json if omitted)
    #[arg(long)]
    pub addr: Option<String>,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct UpdateArgs {
    #[command(subcommand)]
    pub action: Option<UpdateAction>,
    /// GitHub download mirror prefix, e.g. https://ghfast.top/
    #[arg(long, env = "WASMLINE_UI_UPDATE_MIRROR")]
    pub mirror: Option<String>,
    /// HTTP(S) proxy URL for update requests
    #[arg(long)]
    pub proxy: Option<String>,
    /// GitHub token for private repositories / higher API limits
    #[arg(long, env = "WASMLINE_UI_GITHUB_TOKEN")]
    pub github_token: Option<String>,
    /// Install to user-local ~/.local/bin/wasmline-ui (no root / package manager needed)
    #[arg(long)]
    pub user: bool,
    /// Explicit destination path for the downloaded binary
    #[arg(long)]
    pub to: Option<PathBuf>,
    /// Reinstall even when already on the latest version
    #[arg(long)]
    pub force: bool,
    /// Do not automatically restart the active user service after updating
    #[arg(long)]
    pub no_restart: bool,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum UpdateAction {
    /// Only check whether a newer release is available
    Check,
}
