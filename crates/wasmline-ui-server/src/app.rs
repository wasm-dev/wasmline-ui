use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_json::json;

use crate::config::{
    discover_default_addr, runtime_info_path, Config, RuntimeEndpointInfo, StatusArgs,
};
use crate::state::AppState;

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

pub(crate) fn display_url(host: &str, port: u16) -> String {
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

fn listen_address(host: &str, port: u16) -> Result<SocketAddr> {
    let host = host.trim_matches(['[', ']']);
    let address = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    address.parse().with_context(|| format!("invalid listen address {address}"))
}

struct RuntimeFiles {
    pid_path: PathBuf,
    runtime_path: PathBuf,
}

impl RuntimeFiles {
    fn create(data_dir: &std::path::Path, info: &RuntimeEndpointInfo) -> Result<Self> {
        let pid_path = data_dir.join("wasmline-ui.pid");
        let runtime_path = runtime_info_path(data_dir);
        std::fs::write(&pid_path, format!("{}\n", info.pid))?;
        let json = serde_json::to_string_pretty(info)?;
        std::fs::write(&runtime_path, format!("{json}\n"))?;
        Ok(Self { pid_path, runtime_path })
    }
}

impl Drop for RuntimeFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.pid_path);
        let _ = std::fs::remove_file(&self.runtime_path);
    }
}

async fn wait_for_termination_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = sigterm.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

pub(crate) async fn run_server(config: Config) -> Result<()> {
    let address = listen_address(&config.host, config.port)?;
    let open = config.open;
    let host = config.host.clone();
    let port = config.port;
    // AppState is the sole directory/database/catalog initialization path.
    let state = AppState::new(config).await?;
    let app = crate::api::router(state.clone());
    let listener = tokio::net::TcpListener::bind(address).await?;
    let url = display_url(&host, port);
    let runtime_info = RuntimeEndpointInfo {
        pid: std::process::id(),
        host: host.clone(),
        port,
        url: url.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        started_at: state.started_at.to_rfc3339(),
    };
    // Bind before publishing PID & runtime.json, and remove both on all exits, including errors.
    let _runtime_files = RuntimeFiles::create(&state.config.data_dir, &runtime_info)?;
    println!("wasmline-ui listening on {url}");
    if host == "0.0.0.0" || host == "::" { println!("LAN mode: bind address is {address}"); }
    if open { open_browser(&url); }
    let shutdown_state = state.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = wait_for_termination_signal() => {}
                _ = shutdown_state.shutdown_notify.notified() => {}
            }
            crate::build::request_shutdown(&shutdown_state).await;
        })
        .await?;
    drop(_runtime_files);
    if state.restart_requested.load(std::sync::atomic::Ordering::SeqCst) {
        let override_endpoint = state.restart_endpoint.lock().await.clone();
        let override_exe = state.restart_executable.lock().await.clone();
        tracing::info!(?override_endpoint, ?override_exe, "restarting wasmline-ui process");
        crate::update::exec_restart_current_process(
            override_exe.as_deref(),
            override_endpoint.as_ref().map(|(h, p)| (h.as_str(), *p)),
        )?;
    }
    Ok(())
}

pub(crate) async fn probe_status(args: StatusArgs) -> Result<()> {
    let addr = args.addr.unwrap_or_else(discover_default_addr);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()?;
    let url = format!("http://{addr}/api/health");
    match client.get(&url).send().await {
        Ok(response) if response.status().is_success() => {
            let body: serde_json::Value = response.json().await.unwrap_or(json!({}));
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "running": true,
                        "addr": addr,
                        "health": body,
                    }))?
                );
            } else {
                println!(
                    "running at http://{addr}/ ({})",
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
                        "addr": addr,
                    }))?
                );
            } else {
                println!("not running at http://{addr}/");
            }
            std::process::exit(1);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_listen_addresses_and_browser_urls_use_brackets() {
        assert_eq!(listen_address("::1", 8787).unwrap().to_string(), "[::1]:8787");
        assert_eq!(listen_address("[::1]", 8787).unwrap().to_string(), "[::1]:8787");
        assert_eq!(display_url("::", 8787), "http://[::1]:8787/");
        assert_eq!(display_url("0.0.0.0", 8787), "http://127.0.0.1:8787/");
        assert_eq!(display_url("::1", 8787), "http://[::1]:8787/");
    }
}
