use axum::{extract::{Query, State}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use wasmline_ui_core::aot::{generation_for_version, profile_matrix, validate_lock};
use wasmline_ui_core::EngineKind;

use crate::state::AppState;
use super::compilers::profile_entries_json;
use super::error::{ApiError, ApiResult};

pub async fn catalog(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let validation = validate_lock(&state.lock);
    let bundled = wasmline_ui_core::aot::bundled_catalog().ok();
    let lock_matches_bundled = bundled
        .as_ref()
        .map(|catalog| *catalog == state.lock.release_catalog)
        .unwrap_or(false);
    Ok(Json(json!({
        "catalog": &*state.catalog,
        "lock": &*state.lock,
        "matrix": profile_matrix(&state.lock),
        "validation": {
            "ok": validation.is_ok() && lock_matches_bundled,
            "error": validation.err().map(|error| error.to_string()),
        }
    })))
}

pub async fn catalog_validate(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let validation = validate_lock(&state.lock);
    let bundled = wasmline_ui_core::aot::bundled_catalog().map_err(|error| ApiError::internal(error))?;
    let matches = bundled == state.lock.release_catalog;
    let mut errors = Vec::new();
    if let Err(error) = validation {
        errors.push(error.to_string());
    }
    if !matches {
        errors.push("packaged catalog does not match the lock release catalog".into());
    }
    Ok(Json(json!({ "ok": errors.is_empty(), "errors": errors })))
}

pub async fn profiles(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "buildHost": state.config.build_host,
        "profiles": profile_entries_json(&state),
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MatrixQuery {
    pub profile_id: Option<String>,
    pub wasmline_version: Option<String>,
    pub backend: Option<String>,
    pub target: Option<String>,
}

pub async fn matrix(
    State(state): State<AppState>,
    Query(query): Query<MatrixQuery>,
) -> ApiResult<Json<Value>> {
    let mut entries = profile_matrix(&state.lock);
    if let Some(profile_id) = &query.profile_id {
        entries.retain(|entry| entry.profile.id == *profile_id);
    }
    if let Some(backend) = &query.backend {
        let normalized = backend.trim().to_ascii_uppercase();
        entries.retain(|entry| entry.profile.artifact_backend.as_str() == normalized);
    }
    if let Some(version) = &query.wasmline_version {
        let generation = generation_for_version(&state.catalog, version)
            .map_err(|error| ApiError::bad_request(error.to_string()))?;
        entries.retain(|entry| entry.generation == generation);
    }
    if let Some(target) = query.target.as_ref().filter(|value| !value.trim().is_empty()) {
        let target_backend = if target.trim().starts_with("pulley") {
            Some(EngineKind::Pulley)
        } else {
            Some(EngineKind::Cranelift)
        };
        if let Some(backend) = target_backend {
            entries.retain(|entry| entry.profile.artifact_backend == backend);
        }
    }
    Ok(Json(json!({
        "matrix": entries,
        "catalog": &*state.catalog,
        "profiles": state.lock.profiles,
    })))
}
