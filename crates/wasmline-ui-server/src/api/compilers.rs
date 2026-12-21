use axum::{extract::{Path, Query, State}, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use wasmline_ui_core::aot::{compiler_asset_for, profile_matrix};

use crate::compiler_cache::{
    cache_dir, cancel_compiler_download, ensure_compiler, executable_path, is_installed, remove_compiler,
};
use crate::state::AppState;
use super::error::{ApiError, ApiResult};

fn asset_json(state: &AppState, profile_id: &str, asset: &wasmline_ui_core::aot::CompilerAsset) -> Value {
    let installed = is_installed(&state.config, asset);
    let cache_dir = cache_dir(&state.config, asset);
    let executable = executable_path(&state.config, asset);
    json!({
        "profileId": profile_id,
        "buildHost": asset.build_host,
        "distribution": asset.distribution,
        "archiveFormat": asset.archive_format,
        "assetId": asset.asset_id,
        "archiveName": asset.archive_name,
        "downloadUrls": asset.download_urls,
        "archiveSha256": asset.archive_sha256,
        "archiveSize": asset.archive_size,
        "executableRelativePath": asset.executable_relative_path,
        "executableSha256": asset.executable_sha256,
        "installed": installed,
        "cacheDir": cache_dir,
        "executablePath": executable,
    })
}

pub(super) fn profile_entries_json(state: &AppState) -> Vec<Value> {
    let matrix = profile_matrix(&state.lock);
    matrix
        .into_iter()
        .map(|entry| {
            let assets = entry
                .compiler_assets
                .iter()
                .map(|asset| asset_json(state, &entry.profile.id, asset))
                .collect::<Vec<_>>();
            json!({
                "profile": entry.profile,
                "generation": entry.generation,
                "fromWasmlineVersion": entry.from_wasmline_version,
                "backendEpoch": entry.backend_epoch,
                "assets": assets,
            })
        })
        .collect()
}

pub async fn compilers_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let mut assets = Vec::new();
    for entry in profile_matrix(&state.lock) {
        for asset in &entry.compiler_assets {
            let mut item = asset_json(&state, &entry.profile.id, asset);
            if let Value::Object(map) = &mut item {
                map.insert("profile".into(), serde_json::to_value(&entry.profile)?);
            }
            assets.push(item);
        }
    }
    Ok(Json(json!({
        "buildHost": state.config.build_host,
        "offline": state.config.offline,
        "cacheDir": state.config.cache_dir,
        "assets": assets,
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BuildHostQuery {
    pub build_host: Option<String>,
}

pub async fn compiler_install(
    State(state): State<AppState>,
    Path(profile_id): Path<String>,
    Query(query): Query<BuildHostQuery>,
) -> ApiResult<Json<Value>> {
    let build_host = query.build_host.unwrap_or_else(|| state.config.build_host.clone());
    let asset = compiler_asset_for(&state.lock, &profile_id, &build_host)
        .ok_or_else(|| ApiError::not_found(format!("no compiler asset for profile '{profile_id}' on '{build_host}'")))?;
    if state.config.offline {
        return Err(ApiError::bad_request("server is offline; compiler downloads are disabled"));
    }
    let executable = ensure_compiler(&state, &asset, true)
        .await
        .map_err(|error| ApiError::internal(error))?;
    Ok(Json(json!({
        "ok": true,
        "profileId": profile_id,
        "buildHost": build_host,
        "executablePath": executable,
        "asset": asset_json(&state, &profile_id, &asset),
    })))
}

pub async fn compiler_downloads(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let items: Vec<_> = state.compiler_downloads.lock().await.values().cloned().collect();
    Ok(Json(json!({ "downloads": items })))
}

pub async fn compiler_cancel(
    State(state): State<AppState>,
    Path(profile_id): Path<String>,
    Query(query): Query<BuildHostQuery>,
) -> ApiResult<Json<Value>> {
    let build_host = query.build_host.unwrap_or_else(|| state.config.build_host.clone());
    let cancelled = cancel_compiler_download(&state, &profile_id, &build_host).await;
    Ok(Json(json!({ "ok": true, "cancelled": cancelled })))
}

pub async fn compiler_delete(
    State(state): State<AppState>,
    Path(profile_id): Path<String>,
    Query(query): Query<BuildHostQuery>,
) -> ApiResult<Json<Value>> {
    let build_host = query.build_host.unwrap_or_else(|| state.config.build_host.clone());
    let asset = compiler_asset_for(&state.lock, &profile_id, &build_host)
        .ok_or_else(|| ApiError::not_found(format!("no compiler asset for profile '{profile_id}' on '{build_host}'")))?;
    remove_compiler(&state.config, &asset).map_err(|error| ApiError::internal(error))?;
    Ok(Json(json!({ "ok": true })))
}
