use axum::extract::{Path, State};
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use super::download::download;
use super::error::{ApiError, ApiResult};
use crate::state::AppState;
use crate::{db, storage};

pub async fn artifacts_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let artifacts = db::artifacts::list(&state.pool)
        .await?
        .iter()
        .map(db::artifacts::Artifact::to_json)
        .collect::<Vec<_>>();
    Ok(Json(json!({ "artifacts": artifacts })))
}

pub async fn artifact_get(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let mut payload = artifact.to_json();
    let referencing_jobs = db::artifacts::find_referencing_jobs(&state.pool, &sha256)
        .await
        .unwrap_or_default();
    let referencing_packages = db::artifacts::find_referencing_packages(&state.pool, &sha256)
        .await
        .unwrap_or_default();
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("referencingJobs".into(), json!(referencing_jobs));
        obj.insert("referencingPackages".into(), json!(referencing_packages));
    }
    Ok(Json(payload))
}

pub async fn artifact_download(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Response> {
    let artifact = db::artifacts::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let path = storage::artifact_path(
        &state.config,
        &artifact.relative_path,
        &sha256,
        &artifact.format,
    )
    .map_err(|_| ApiError::not_found("artifact file is missing from the content store"))?;
    let filename = format!("{sha256}.{}", storage::artifact_format_extension(&artifact.format));
    download(&path, &filename, "artifact file is missing from the content store").await
}

pub async fn artifact_delete(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let path = storage::artifact_path(
        &state.config,
        &artifact.relative_path,
        &sha256,
        &artifact.format,
    )
    .map_err(|_| ApiError::not_found("artifact file is missing from the content store"))?;
    let _ = tokio::fs::remove_file(&path).await;
    db::artifacts::delete(&state.pool, &sha256).await?;
    db::audit::record(
        &state.pool,
        "artifact.delete",
        "artifact",
        Some(&sha256),
        "ok",
        Some(json!({ "format": artifact.format, "sizeBytes": artifact.size_bytes })),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}
