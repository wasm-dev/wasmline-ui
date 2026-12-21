use std::sync::atomic::Ordering;

use axum::{extract::State, Json};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::app::display_url;
use crate::config::{
    load_persisted_server_config, save_persisted_server_config, server_config_path,
    validate_listen_endpoint, DEFAULT_PORT,
};
use crate::daemon::{self, DaemonStatus};
use crate::state::AppState;
use super::error::{ApiError, ApiResult};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverview {
    pub name: String,
    pub version: String,
    pub pid: u32,
    pub host: String,
    pub port: u16,
    pub default_port: u16,
    pub requested_port: u16,
    pub port_fallback: bool,
    pub url: String,
    pub lan_enabled: bool,
    pub configured_host: String,
    pub configured_port: u16,
    pub pending_restart: bool,
    pub started_at: String,
    pub uptime_seconds: i64,
    pub executable_path: String,
    pub config_path: String,
    pub active_jobs: usize,
    pub daemon: DaemonStatus,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceConfigRequest {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub restart: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DaemonControlRequest {
    pub action: String,
    pub host: Option<String>,
    pub port: Option<u16>,
}

async fn build_overview(state: &AppState) -> ServiceOverview {
    let saved = load_persisted_server_config(&state.config.data_dir);
    let configured_host = saved
        .as_ref()
        .map(|cfg| cfg.host.clone())
        .unwrap_or_else(|| state.config.host.clone());
    let configured_port = saved
        .as_ref()
        .map(|cfg| cfg.port)
        .unwrap_or(state.config.port);
    let pending_restart = configured_host != state.config.host || configured_port != state.config.port;
    let active_jobs = state.cancels.lock().await.len();
    let daemon = daemon::inspect_status();
    let executable_path = std::env::current_exe()
        .ok()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let uptime_seconds = (Utc::now() - state.started_at).num_seconds().max(0);

    ServiceOverview {
        name: "wasmline-ui".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        pid: std::process::id(),
        host: state.config.host.clone(),
        port: state.config.port,
        default_port: DEFAULT_PORT,
        requested_port: state.config.requested_port,
        port_fallback: state.config.requested_port != state.config.port,
        url: display_url(&state.config.host, state.config.port),
        lan_enabled: matches!(state.config.host.as_str(), "0.0.0.0" | "::"),
        configured_host,
        configured_port,
        pending_restart,
        started_at: state.started_at.to_rfc3339(),
        uptime_seconds,
        executable_path,
        config_path: server_config_path(&state.config.data_dir).display().to_string(),
        active_jobs,
        daemon,
    }
}

fn schedule_server_restart(
    state: AppState,
    endpoint: Option<(String, u16)>,
    via_daemon: bool,
) {
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(320)).await;
        if via_daemon {
            if let Err(error) = daemon::restart_service() {
                tracing::error!(?error, "daemon restart failed; falling back to in-process exec restart");
                if let Some(target) = endpoint {
                    *state.restart_endpoint.lock().await = Some(target);
                }
                state.restart_requested.store(true, Ordering::SeqCst);
                state.shutdown_notify.notify_one();
            }
        } else {
            if let Some(target) = endpoint {
                *state.restart_endpoint.lock().await = Some(target);
            }
            state.restart_requested.store(true, Ordering::SeqCst);
            state.shutdown_notify.notify_one();
        }
    });
}

pub async fn service_get(State(state): State<AppState>) -> ApiResult<Json<ServiceOverview>> {
    Ok(Json(build_overview(&state).await))
}

pub async fn service_config_put(
    State(state): State<AppState>,
    Json(request): Json<ServiceConfigRequest>,
) -> ApiResult<Json<Value>> {
    let (host, port, socket) =
        validate_listen_endpoint(&request.host, request.port).map_err(ApiError::bad_request)?;

    let changed = host != state.config.host || port != state.config.port;
    if changed {
        // Probe bind availability before persisting so an occupied/privileged port fails cleanly.
        if let Err(error) = std::net::TcpListener::bind(socket) {
            return Err(ApiError::bad_request(format!(
                "cannot bind {socket}: {error}"
            )));
        }
    }

    let saved = save_persisted_server_config(&state.config.data_dir, &host, port)
        .map_err(ApiError::bad_request)?;

    let daemon_synced = daemon::sync_unit_if_installed(&saved.host, saved.port, &state.config.wasmline_home)
        .unwrap_or(false);

    let overview = build_overview(&state).await;
    let target_url = display_url(&saved.host, saved.port);

    if request.restart {
        let via_daemon = overview.daemon.running_under_daemon && daemon_synced;
        schedule_server_restart(state.clone(), Some((saved.host.clone(), saved.port)), via_daemon);
    }

    Ok(Json(json!({
        "ok": true,
        "host": saved.host,
        "port": saved.port,
        "targetUrl": target_url,
        "daemonSynced": daemon_synced,
        "restarting": request.restart,
        "service": overview,
    })))
}

pub async fn service_restart(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let overview = build_overview(&state).await;
    let target_host = overview.configured_host.clone();
    let target_port = overview.configured_port;
    let target_url = display_url(&target_host, target_port);

    let daemon_synced = if overview.daemon.installed {
        daemon::sync_unit_if_installed(&target_host, target_port, &state.config.wasmline_home)
            .unwrap_or(false)
    } else {
        false
    };

    let via_daemon = overview.daemon.running_under_daemon;
    let mode = if via_daemon { "daemon" } else { "exec" };
    schedule_server_restart(
        state.clone(),
        Some((target_host.clone(), target_port)),
        via_daemon,
    );

    Ok(Json(json!({
        "ok": true,
        "restarting": true,
        "mode": mode,
        "daemonSynced": daemon_synced,
        "host": target_host,
        "port": target_port,
        "targetUrl": target_url,
    })))
}

pub async fn service_daemon(
    State(state): State<AppState>,
    Json(request): Json<DaemonControlRequest>,
) -> ApiResult<Json<Value>> {
    let action = request.action.trim().to_ascii_lowercase();
    let current = daemon::inspect_status();
    if !current.supported {
        return Err(ApiError::bad_request(current.detail));
    }

    let saved = load_persisted_server_config(&state.config.data_dir);
    let target_host = request
        .host
        .or_else(|| saved.as_ref().map(|cfg| cfg.host.clone()))
        .unwrap_or_else(|| state.config.host.clone());
    let target_port = request
        .port
        .or_else(|| saved.as_ref().map(|cfg| cfg.port))
        .unwrap_or(state.config.port);

    match action.as_str() {
        "install" => {
            let (host, port, _) =
                validate_listen_endpoint(&target_host, target_port).map_err(ApiError::bad_request)?;
            let _ = save_persisted_server_config(&state.config.data_dir, &host, port);
            let same_endpoint_as_standalone =
                !current.running_under_daemon && host == state.config.host && port == state.config.port;
            let unit_path = daemon::install_service(
                &host,
                port,
                &state.config.wasmline_home,
                !same_endpoint_as_standalone,
            )
            .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;

            if same_endpoint_as_standalone {
                // Seamlessly hand off the listen port from this foreground process to the newly installed daemon.
                let handoff_state = state.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(320)).await;
                    handoff_state.handoff_to_daemon.store(true, Ordering::SeqCst);
                    handoff_state.shutdown_notify.notify_one();
                });
                return Ok(Json(json!({
                    "ok": true,
                    "action": "install",
                    "restarting": true,
                    "handoff": true,
                    "message": format!("Installed user service ({}) and handing off {host}:{port} to background daemon…", unit_path.display()),
                    "daemon": daemon::inspect_status(),
                })));
            }

            let updated = daemon::inspect_status();
            Ok(Json(json!({
                "ok": true,
                "action": "install",
                "restarting": false,
                "message": format!("Installed and started user service ({}) for {host}:{port}", unit_path.display()),
                "daemon": updated,
            })))
        }
        "enable" => {
            daemon::set_autostart(true).map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
            Ok(Json(json!({
                "ok": true,
                "action": "enable",
                "restarting": false,
                "message": "Autostart at login enabled.",
                "daemon": daemon::inspect_status(),
            })))
        }
        "disable" => {
            daemon::set_autostart(false).map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
            Ok(Json(json!({
                "ok": true,
                "action": "disable",
                "restarting": false,
                "message": "Autostart at login disabled; current server keeps running.",
                "daemon": daemon::inspect_status(),
            })))
        }
        "uninstall" => {
            // Keep the active wasmline-ui process alive when removing autostart/service unit from Web UI.
            daemon::uninstall_service_keep_running()
                .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
            Ok(Json(json!({
                "ok": true,
                "action": "uninstall",
                "restarting": false,
                "stopping": false,
                "message": "Removed background service unit and disabled autostart. The current wasmline-ui session remains running.",
                "daemon": daemon::inspect_status(),
            })))
        }
        "start" => {
            if !current.running_under_daemon && target_host == state.config.host && target_port == state.config.port {
                // Seamlessly release the foreground listener and start the installed daemon on the same port.
                let _ = daemon::sync_unit_if_installed(&target_host, target_port, &state.config.wasmline_home);
                let handoff_state = state.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(320)).await;
                    handoff_state.handoff_to_daemon.store(true, Ordering::SeqCst);
                    handoff_state.shutdown_notify.notify_one();
                });
                return Ok(Json(json!({
                    "ok": true,
                    "action": "start",
                    "restarting": true,
                    "handoff": true,
                    "message": format!("Handing off {target_host}:{target_port} from foreground server to background daemon…"),
                    "daemon": current,
                })));
            }
            tokio::task::spawn_blocking(daemon::start_service)
                .await
                .map_err(|error| ApiError::bad_request(format!("failed to join daemon start task: {error}")))?
                .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
            Ok(Json(json!({
                "ok": true,
                "action": "start",
                "restarting": false,
                "message": "User service started.",
                "daemon": daemon::inspect_status(),
            })))
        }
        "stop" => {
            if current.running_under_daemon {
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(320)).await;
                    let _ = daemon::stop_service();
                });
                Ok(Json(json!({
                    "ok": true,
                    "action": "stop",
                    "restarting": false,
                    "stopping": true,
                    "message": "Scheduled stop of the active user service.",
                    "daemon": current,
                })))
            } else {
                daemon::stop_service()
                    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
                Ok(Json(json!({
                    "ok": true,
                    "action": "stop",
                    "restarting": false,
                    "message": "User service stopped.",
                    "daemon": daemon::inspect_status(),
                })))
            }
        }
        "restart" => {
            let _ = daemon::sync_unit_if_installed(&target_host, target_port, &state.config.wasmline_home);
            if current.running_under_daemon {
                schedule_server_restart(state.clone(), Some((target_host, target_port)), true);
                Ok(Json(json!({
                    "ok": true,
                    "action": "restart",
                    "restarting": true,
                    "message": "Restarting user service…",
                    "daemon": current,
                })))
            } else {
                daemon::restart_service()
                    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
                Ok(Json(json!({
                    "ok": true,
                    "action": "restart",
                    "restarting": false,
                    "message": "User service restarted.",
                    "daemon": daemon::inspect_status(),
                })))
            }
        }
        other => Err(ApiError::bad_request(format!(
            "unsupported daemon action '{other}'; expected install, uninstall, enable, disable, start, stop, or restart"
        ))),
    }
}
