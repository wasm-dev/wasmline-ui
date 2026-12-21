use std::path::PathBuf;
use std::sync::atomic::Ordering;

use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use crate::daemon;
use crate::state::AppState;
use crate::update::{self, ApplyUpdateResult, UpdateCheckResult};
use super::error::{ApiError, ApiResult};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckQuery {
    pub mirror: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplyRequest {
    pub mirror: Option<String>,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    pub install_to_user: bool,
}

pub async fn update_check(
    State(state): State<AppState>,
    Query(query): Query<UpdateCheckQuery>,
) -> ApiResult<Json<UpdateCheckResult>> {
    if state.config.offline {
        return Err(ApiError::bad_request(
            "offline mode is enabled; remote update checks are disabled",
        ));
    }
    let result = update::check_latest(
        &state.http,
        state.config.github_token.as_deref(),
        query.mirror.as_deref(),
    )
    .await
    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
    Ok(Json(result))
}

pub async fn update_apply(
    State(state): State<AppState>,
    Json(request): Json<UpdateApplyRequest>,
) -> ApiResult<Json<ApplyUpdateResult>> {
    if state.config.offline {
        return Err(ApiError::bad_request(
            "offline mode is enabled; remote updates are disabled",
        ));
    }

    // Automatically migrate to user-writable ~/.local/bin/wasmline-ui when running from a
    // read-only system path (e.g. /usr/bin/wasmline-ui), so Web UI one-click update always works.
    let current_writable = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.canonicalize().ok().or(Some(exe)))
        .and_then(|exe| exe.parent().map(update::is_dir_writable))
        .unwrap_or(false);
    let install_to_user = request.install_to_user || (!current_writable && update::user_install_path().is_some());

    let mut result = update::download_and_install(
        &state.http,
        state.config.github_token.as_deref(),
        request.mirror.as_deref(),
        request.force,
        None,
        install_to_user,
    )
    .await
    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;

    if result.updated {
        let installed_path = PathBuf::from(&result.install_path);
        let daemon_status = daemon::inspect_status();
        let daemon_synced = daemon::sync_unit_if_installed_with_exe(
            &state.config.host,
            state.config.port,
            &state.config.wasmline_home,
            Some(&installed_path),
        )
        .unwrap_or(false);
        let restart_via_daemon = daemon_status.running_under_daemon && daemon_synced;
        result.restarting = true;
        result.restarted_service = restart_via_daemon;

        let restart_state = state.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(350)).await;
            if restart_via_daemon {
                if let Err(error) = daemon::restart_service() {
                    tracing::error!(?error, "daemon restart after update failed; falling back to exec");
                    *restart_state.restart_executable.lock().await = Some(installed_path);
                    restart_state.restart_requested.store(true, Ordering::SeqCst);
                    restart_state.shutdown_notify.notify_one();
                }
            } else {
                *restart_state.restart_executable.lock().await = Some(installed_path);
                restart_state.restart_requested.store(true, Ordering::SeqCst);
                restart_state.shutdown_notify.notify_one();
            }
        });
    }
    Ok(Json(result))
}
