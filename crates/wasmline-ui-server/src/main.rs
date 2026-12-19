mod api;
mod build;
mod compiler_cache;
mod config;
mod db;
mod github;
mod state;
mod wlm;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;

use anyhow::{anyhow, bail, Context, Result};
use axum::body::Body;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{middleware, Json, Router};
use clap::Parser;
use rust_embed::RustEmbed;
use serde_json::json;

use crate::config::{Cli, Command, Config, DaemonAction, StatusArgs};
use crate::state::AppState;

#[derive(RustEmbed)]
#[folder = "../../web/dist/"]
struct Assets;

async fn static_asset(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response();
    }
    let candidate = if path.is_empty() { "index.html" } else { path };
    let (content, served_path) = match Assets::get(candidate) {
        Some(content) => (content, candidate),
        None => match Assets::get("index.html") {
            Some(content) => (content, "index.html"),
            None => return (StatusCode::NOT_FOUND, "wasmline-ui web assets are not built").into_response(),
        },
    };
    let mime = mime_guess::from_path(served_path)
        .first_or_else(|| mime_guess::mime::TEXT_HTML_UTF_8);
    // Hashed bundles can be cached forever; index.html must always be fresh so
    // a rebuilt UI is picked up immediately after upgrading or restarting.
    let cache_control = if served_path == "index.html" {
        "no-store"
    } else if served_path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else if served_path.starts_with("fonts/") {
        "public, max-age=604800"
    } else {
        "no-cache"
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::CACHE_CONTROL, cache_control)
        .body(Body::from(content.data.into_owned()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn display_url(host: &str, port: u16) -> String {
    let display_host = match host {
        "0.0.0.0" => "127.0.0.1",
        "::" => "[::1]",
        other => other,
    };
    if display_host.contains(':') && !display_host.starts_with('[') {
        format!("http://[{display_host}]:{port}/")
    } else {
        format!("http://{display_host}:{port}/")
    }
}

async fn run_server(config: Config) -> Result<()> {
    config.ensure_dirs()?;
    let address: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .with_context(|| format!("invalid listen address {}:{}", config.host, config.port))?;
    let open = config.open;
    let host = config.host.clone();
    let port = config.port;
    let pid_path = config.data_dir.join("wasmline-ui.pid");
    std::fs::write(&pid_path, format!("{}\n", std::process::id()))?;
    let state = AppState::new(config).await?;

    let protected = Router::new()
        .route("/api/status", get(api::status))
        .route("/api/catalog", get(api::catalog))
        .route("/api/catalog/validate", post(api::catalog_validate))
        .route("/api/profiles", get(api::profiles))
        .route("/api/compilers", get(api::compilers_list))
        .route("/api/compilers/{profile_id}/install", post(api::compiler_install))
        .route("/api/compilers/{profile_id}", axum::routing::delete(api::compiler_delete))
        .route("/api/matrix", get(api::matrix))
        .route("/api/builds", get(api::builds_list).post(api::build_create))
        .route("/api/builds/{id}", get(api::build_get))
        .route("/api/builds/{id}/logs/stream", get(api::build_logs_stream))
        .route("/api/builds/{id}/cancel", post(api::build_cancel))
        .route("/api/builds/{id}/retry", post(api::build_retry))
        .route("/api/artifacts", get(api::artifacts_list))
        .route("/api/artifacts/{sha256}", get(api::artifact_get).delete(api::artifact_delete))
        .route("/api/artifacts/{sha256}/download", get(api::artifact_download))
        .route("/api/analyze/wasm", post(api::analyze_upload))
        .route("/api/analyze/artifact/{sha256}", post(api::analyze_artifact))
        .route("/api/analysis/{sha256}", get(api::analysis_get))
        .route("/api/wlm/inspect", post(api::wlm_inspect))
        .route("/api/wlm/sign", post(api::wlm_sign))
        .route("/api/wlm/packages", get(api::packages_list))
        .route("/api/wlm/packages/{sha256}/download", get(api::package_download))
        .route("/api/github/resolve", post(api::github_resolve))
        .route("/api/settings", get(api::settings_get).put(api::settings_put))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            api::auth_middleware,
        ));

    let app = Router::new()
        .route("/api/health", get(api::health))
        .merge(protected)
        .fallback(static_asset)
        .layer(DefaultBodyLimit::max(state.config.max_upload_bytes))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(address).await?;
    let url = display_url(&host, port);
    println!("wasmline-ui listening on {url}");
    if host == "0.0.0.0" || host == "::" {
        println!("LAN mode: bind address is {address}");
    }
    if open {
        open_browser(&url);
    }
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await;
    let _ = std::fs::remove_file(&pid_path);
    result?;
    Ok(())
}

async fn probe_status(args: StatusArgs) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()?;
    let url = format!("http://{}/api/health", args.addr);
    match client.get(&url).send().await {
        Ok(response) if response.status().is_success() => {
            let body: serde_json::Value = response.json().await.unwrap_or(json!({}));
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "running": true,
                        "addr": args.addr,
                        "health": body,
                    }))?
                );
            } else {
                println!(
                    "running at http://{}/ ({})",
                    args.addr,
                    body.get("version").and_then(|value| value.as_str()).unwrap_or("unknown version")
                );
            }
        }
        _ => {
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "running": false,
                        "addr": args.addr,
                    }))?
                );
            } else {
                println!("not running at http://{}/", args.addr);
            }
            std::process::exit(1);
        }
    }
    Ok(())
}

fn run_checked(program: &str, args: &[&str]) -> Result<()> {
    let status = ProcessCommand::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to run {program}"))?;
    if !status.success() {
        bail!("{program} {} failed with {status}", args.join(" "));
    }
    Ok(())
}

fn run_quiet(program: &str, args: &[&str]) -> Result<bool> {
    let status = ProcessCommand::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to run {program}"))?;
    Ok(status.success())
}

#[cfg(target_os = "linux")]
fn service_unit_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join(".config/systemd/user/wasmline-ui.service"))
}

#[cfg(target_os = "linux")]
fn daemon_action(action: DaemonAction) -> Result<()> {
    const UNIT: &str = "wasmline-ui.service";
    match action {
        DaemonAction::Install(options) => {
            let exe = std::env::current_exe()?.canonicalize()?;
            let home = options
                .wasmline_home
                .or_else(|| std::env::var_os("WASMLINE_HOME").map(PathBuf::from))
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".wasmline")
                });
            let unit_path = service_unit_path()?;
            if let Some(parent) = unit_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let unit = format!(
                "[Unit]\nDescription=wasmline-ui\nAfter=network.target\n\n[Service]\nExecStart={} serve --host {} --port {}\nRestart=on-failure\nEnvironment=WASMLINE_HOME={}\n\n[Install]\nWantedBy=default.target\n",
                exe.display(),
                options.host,
                options.port,
                home.display()
            );
            std::fs::write(&unit_path, unit)?;
            run_checked("systemctl", &["--user", "daemon-reload"])?;
            run_checked("systemctl", &["--user", "enable", "--now", UNIT])?;
            println!(
                "installed and started {UNIT} ({}), logs: journalctl --user -u {UNIT}",
                unit_path.display()
            );
        }
        DaemonAction::Uninstall => {
            let _ = run_quiet("systemctl", &["--user", "disable", "--now", UNIT]);
            let path = service_unit_path()?;
            if path.exists() {
                std::fs::remove_file(path)?;
            }
            let _ = run_checked("systemctl", &["--user", "daemon-reload"]);
            println!("removed {UNIT}");
        }
        DaemonAction::Start => run_checked("systemctl", &["--user", "start", UNIT])?,
        DaemonAction::Stop => run_checked("systemctl", &["--user", "stop", UNIT])?,
        DaemonAction::Restart => run_checked("systemctl", &["--user", "restart", UNIT])?,
        DaemonAction::Status => {
            let status = ProcessCommand::new("systemctl")
                .args(["--user", "status", "--no-pager", UNIT])
                .status()?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn service_plist_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join("Library/LaunchAgents/dev.wasmline.ui.plist"))
}

#[cfg(target_os = "macos")]
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(target_os = "macos")]
fn daemon_action(action: DaemonAction) -> Result<()> {
    const LABEL: &str = "dev.wasmline.ui";
    let uid_output = ProcessCommand::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();
    let domain_target = format!("gui/{uid}/{LABEL}");
    let domain = format!("gui/{uid}");
    match action {
        DaemonAction::Install(options) => {
            let exe = std::env::current_exe()?.canonicalize()?;
            let home = options
                .wasmline_home
                .or_else(|| std::env::var_os("WASMLINE_HOME").map(PathBuf::from))
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".wasmline")
                });
            let plist_path = service_plist_path()?;
            if let Some(parent) = plist_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let log_path = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Logs/wasmline-ui.log");
            let plist = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n<key>Label</key><string>{LABEL}</string>\n<key>ProgramArguments</key>\n<array>\n<string>{}</string>\n<string>serve</string>\n<string>--host</string>\n<string>{}</string>\n<string>--port</string>\n<string>{}</string>\n</array>\n<key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n<key>EnvironmentVariables</key>\n<dict>\n<key>WASMLINE_HOME</key><string>{}</string>\n</dict>\n<key>StandardOutPath</key><string>{}</string>\n<key>StandardErrorPath</key><string>{}</string>\n</dict>\n</plist>\n",
                xml_escape(&exe.to_string_lossy()),
                xml_escape(&options.host),
                options.port,
                xml_escape(&home.to_string_lossy()),
                xml_escape(&log_path.to_string_lossy()),
                xml_escape(&log_path.to_string_lossy()),
            );
            std::fs::write(&plist_path, plist)?;
            let plist_string = plist_path.to_string_lossy().to_string();
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
            println!("installed and started {LABEL} ({})", plist_path.display());
        }
        DaemonAction::Uninstall => {
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            let path = service_plist_path()?;
            if path.exists() {
                std::fs::remove_file(path)?;
            }
            println!("removed {LABEL}");
        }
        DaemonAction::Start => {
            let plist_string = service_plist_path()?.to_string_lossy().to_string();
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
        }
        DaemonAction::Stop => run_checked("launchctl", &["bootout", &domain_target])?,
        DaemonAction::Restart => {
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            let plist_string = service_plist_path()?.to_string_lossy().to_string();
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
        }
        DaemonAction::Status => {
            let status = ProcessCommand::new("launchctl")
                .args(["print", &domain_target])
                .status()?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn daemon_action(_action: DaemonAction) -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)");
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "wasmline_ui=info,tower_http=info".into()),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        None => {
            let config = Config::from_serve(cli.serve);
            run_server(config).await?;
        }
        Some(Command::Serve(args)) => {
            let config = Config::from_serve(args);
            run_server(config).await?;
        }
        Some(Command::Web(args)) => {
            let (config, generated_token) =
                Config::from_web(args).map_err(|message| anyhow!(message))?;
            if generated_token {
                if let Some(token) = &config.auth_token {
                    println!("Auth token for LAN mode: {token}");
                }
            }
            run_server(config).await?;
        }
        Some(Command::Daemon(args)) => {
            daemon_action(args.action)?;
        }
        Some(Command::Status(args)) => {
            probe_status(args).await?;
        }
    }
    Ok(())
}
