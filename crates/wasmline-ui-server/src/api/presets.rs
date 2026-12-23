use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use super::error::{ApiError, ApiResult};
use crate::db;
use crate::state::AppState;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertPresetRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub config: Value,
}

pub async fn presets_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let presets = db::presets::list(&state.pool).await?;
    Ok(Json(json!({ "presets": presets })))
}

pub async fn presets_create(
    State(state): State<AppState>,
    Json(req): Json<UpsertPresetRequest>,
) -> ApiResult<Json<Value>> {
    let name = req.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(ApiError::bad_request(
            "preset name must be between 1 and 80 characters",
        ));
    }
    if !req.config.is_object() {
        return Err(ApiError::bad_request("preset config must be a JSON object"));
    }
    if db::presets::find_by_name(&state.pool, name).await?.is_some() {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            format!("build preset '{name}' already exists"),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let preset =
        db::presets::upsert(&state.pool, &id, name, req.description.trim(), &req.config).await?;
    db::audit::record(
        &state.pool,
        "preset.create",
        "preset",
        Some(&preset.id),
        "ok",
        Some(json!({ "name": preset.name })),
    )
    .await;
    Ok(Json(serde_json::to_value(preset)?))
}

pub async fn presets_update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertPresetRequest>,
) -> ApiResult<Json<Value>> {
    let name = req.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(ApiError::bad_request(
            "preset name must be between 1 and 80 characters",
        ));
    }
    if !req.config.is_object() {
        return Err(ApiError::bad_request("preset config must be a JSON object"));
    }
    if let Some(existing) = db::presets::find_by_name(&state.pool, name).await? {
        if existing.id != id {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                format!("build preset '{name}' already exists"),
            ));
        }
    }
    let preset =
        db::presets::upsert(&state.pool, &id, name, req.description.trim(), &req.config).await?;
    db::audit::record(
        &state.pool,
        "preset.update",
        "preset",
        Some(&preset.id),
        "ok",
        Some(json!({ "name": preset.name })),
    )
    .await;
    Ok(Json(serde_json::to_value(preset)?))
}

pub async fn presets_delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let deleted = db::presets::delete(&state.pool, &id).await?;
    if !deleted {
        return Err(ApiError::not_found("build preset not found"));
    }
    db::audit::record(&state.pool, "preset.delete", "preset", Some(&id), "ok", None).await;
    Ok(Json(json!({ "ok": true })))
}
