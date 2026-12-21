use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_json::json;

use crate::config::{Config, StatusArgs};
use crate::state::AppState;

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

fn listen_address(host: &str, port: u16) -> Result<SocketAddr> {
    let host = host.trim_matches(['[', ']']);
    let address = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    address.parse().with_context(|| format!("invalid listen address {address}"))
}

struct PidFile(PathBuf);

impl PidFile {
    fn create(path: PathBuf) -> Result<Self> {
        std::fs::write(&path, format!("{}\n", std::process::id()))?;
        Ok(Self(path))
    }
}

impl Drop for PidFile {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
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
    // Bind before publishing the PID, and remove it on all exits, including errors.
    let _pid = PidFile::create(state.config.data_dir.join("wasmline-ui.pid"))?;
    let url = display_url(&host, port);
    println!("wasmline-ui listening on {url}");
    if host == "0.0.0.0" || host == "::" { println!("LAN mode: bind address is {address}"); }
    if open { open_browser(&url); }
    let shutdown_state = state.clone();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = shutdown_state.shutdown_notify.notified() => {}
            }
            crate::build::request_shutdown(&shutdown_state).await;
        })
        .await?;
    drop(_pid);
    if state.restart_requested.load(std::sync::atomic::Ordering::SeqCst) {
        tracing::info!("restarting wasmline-ui into updated binary");
        crate::update::exec_restart_current_process()?;
    }
    Ok(())
}

pub(crate) async fn probe_status(args: StatusArgs) -> Result<()> {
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
