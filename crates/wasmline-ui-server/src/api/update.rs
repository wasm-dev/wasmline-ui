use std::sync::atomic::Ordering;

use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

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
    let mut result = update::download_and_install(
        &state.http,
        state.config.github_token.as_deref(),
        request.mirror.as_deref(),
        request.force,
        None,
        false,
    )
    .await
    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;

    if result.updated {
        result.restarting = true;
        let restart_state = state.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(350)).await;
            restart_state.restart_requested.store(true, Ordering::SeqCst);
            restart_state.shutdown_notify.notify_one();
        });
    }
    Ok(Json(result))
}
