use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::Value;

use crate::{github, state::AppState};
use super::error::{ApiError, ApiResult};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubResolveRequest {
    pub url: String,
}

pub async fn github_resolve(
    State(state): State<AppState>,
    Json(request): Json<GithubResolveRequest>,
) -> ApiResult<Json<Value>> {
    let resolved = github::resolve_github(&state, &request.url)
        .await
        .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
    Ok(Json(resolved))
}
