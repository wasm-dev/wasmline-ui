use axum::extract::{Path, State};
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use crate::{db, storage, state::AppState};
use super::download::download;
use super::error::{ApiError, ApiResult};

pub async fn artifacts_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let artifacts = db::artifacts::list(&state.pool).await?.iter().map(db::artifacts::Artifact::to_json).collect::<Vec<_>>();
    Ok(Json(json!({ "artifacts": artifacts })))
}

pub async fn artifact_get(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256).await?.ok_or_else(|| ApiError::not_found("artifact not found"))?;
    Ok(Json(artifact.to_json()))
}

pub async fn artifact_download(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Response> {
    let artifact = db::artifacts::get(&state.pool, &sha256).await?.ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let path = storage::artifact_path(&state.config, &artifact.relative_path, &sha256, &artifact.format)
        .map_err(|_| ApiError::not_found("artifact file is missing from the content store"))?;
    let filename = format!("{sha256}.{}", storage::artifact_format_extension(&artifact.format));
    download(&path, &filename, "artifact file is missing from the content store").await
}

pub async fn artifact_delete(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256).await?.ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let path = storage::artifact_path(&state.config, &artifact.relative_path, &sha256, &artifact.format)
        .map_err(|_| ApiError::not_found("artifact file is missing from the content store"))?;
    let _ = tokio::fs::remove_file(&path).await;
    db::artifacts::delete(&state.pool, &sha256).await?;
    Ok(Json(json!({ "ok": true })))
}
