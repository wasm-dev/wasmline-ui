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
    /// Analyze a local WebAssembly module or component
    Analyze(AnalyzeArgs),
    /// Inspect and verify a local manifest.wlm file
    Inspect(InspectArgs),
    /// Compare two WebAssembly binaries and report size/function/feature deltas
    Diff(DiffArgs),
    /// Generate a fresh Ed25519 signing keypair (printed once, never stored)
    Keygen(KeygenArgs),
    /// Manage cached Wasmtime AOT compiler assets
    Compilers(CompilersArgs),
    /// Clean up temporary files, caches, or unreferenced artifacts
    Gc(GcArgs),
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
    /// Per-target Wasmtime AOT compilation timeout in seconds (default 600)
    #[arg(long, env = "WASMLINE_UI_COMPILE_TIMEOUT_SECS", default_value_t = 600)]
    pub compile_timeout_secs: u64,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ServeArgs {
    /// Listen host (defaults to saved server.json or 127.0.0.1)
    #[arg(long, env = "WASMLINE_UI_HOST")]
    pub host: Option<String>,
    /// Listen port (defaults to saved server.json or 3475)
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
    /// Listen address, e.g. 127.0.0.1:3475 (defaults to saved server.json or 127.0.0.1:3475)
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
    /// Listen port for the service (defaults to saved server.json or 3475)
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
    /// Static release feed URL (latest.json), e.g. a Cloudflare Pages endpoint
    #[arg(long, env = "WASMLINE_UI_UPDATE_FEED_URL")]
    pub feed_url: Option<String>,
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

#[derive(Args, Debug, Clone)]
pub struct AnalyzeArgs {
    /// Path to .wasm file to analyze
    pub input: PathBuf,
    /// Run AOT compatibility pre-flight checks against frozen compile options
    #[arg(long)]
    pub check_compat: bool,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct InspectArgs {
    /// Path to manifest.wlm file to inspect
    pub input: PathBuf,
    /// Additional Ed25519 public key hexes to trust for verification
    #[arg(long = "trusted-key", value_delimiter = ',')]
    pub trusted_keys: Vec<String>,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct DiffArgs {
    /// Baseline (left) .wasm file
    pub left: PathBuf,
    /// Updated (right) .wasm file
    pub right: PathBuf,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct KeygenArgs {
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Clone)]
pub struct CompilersArgs {
    #[command(subcommand)]
    pub action: CompilersAction,
    /// Default wasmline home (~/.wasmline)
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
    /// Compiler cache directory override
    #[arg(long)]
    pub cache_dir: Option<PathBuf>,
    /// Compiler buildHost filter
    #[arg(long, env = "WASMLINE_UI_BUILD_HOST")]
    pub build_host: Option<String>,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CompilersAction {
    /// List bundled compiler assets and local installation status
    List,
    /// Install a compiler asset by profile ID (or 'all' for current host)
    Install {
        /// Profile ID or 'all'
        profile_id: String,
    },
    /// Verify all installed compiler executables and checksums
    Verify,
    /// Remove cached compiler assets
    Clean,
}

#[derive(Args, Debug, Clone)]
pub struct GcArgs {
    /// Default wasmline home (~/.wasmline)
    #[arg(long, env = "WASMLINE_HOME")]
    pub wasmline_home: Option<PathBuf>,
    /// UI data directory override
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    /// Remove temporary download/staging files
    #[arg(long)]
    pub temp: bool,
    /// Remove saved job input Wasm files for finished jobs
    #[arg(long)]
    pub inputs: bool,
    /// Clear cached Wasm analysis records
    #[arg(long)]
    pub analyses: bool,
    /// Remove artifacts unreferenced by any job or signed package
    #[arg(long)]
    pub orphans: bool,
    /// Run all safe cleanups (temp, inputs, analyses, orphans) and SQLite VACUUM
    #[arg(long)]
    pub all: bool,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}
