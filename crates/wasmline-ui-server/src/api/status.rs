use std::collections::BTreeSet;

use axum::{extract::State, Json};
use serde_json::{json, Value};
use wasmline_ui_core::aot::profile_matrix;

use super::error::ApiResult;
use crate::compiler_cache::is_installed;
use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "wasmline-ui",
        "version": env!("CARGO_PKG_VERSION"),
        "pid": std::process::id(),
        "startedAt": state.started_at.to_rfc3339(),
    }))
}

pub async fn status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let stats = crate::db::stats::snapshot(&state.pool).await?;
    let matrix = profile_matrix(&state.lock);
    let installed_assets = matrix
        .iter()
        .flat_map(|entry| entry.compiler_assets.iter())
        .filter(|asset| is_installed(&state.config, asset))
        .map(|asset| asset.archive_sha256.clone())
        .collect::<BTreeSet<_>>()
        .len();
    let total_assets = matrix
        .iter()
        .flat_map(|entry| entry.compiler_assets.iter())
        .map(|asset| asset.archive_sha256.clone())
        .collect::<BTreeSet<_>>()
        .len();
    let cache_dir = state.config.cache_dir.clone();
    let artifacts_dir = state.config.artifacts_dir.clone();
    let (cache_bytes, artifact_bytes_on_disk) = tokio::task::spawn_blocking(move || {
        (
            crate::storage::directory_size(&cache_dir),
            crate::storage::directory_size(&artifacts_dir),
        )
    })
    .await
    .unwrap_or((0, 0));
    let trusted_key_count = crate::wlm::collect_trusted_keys(&state, &[]).await.len();
    Ok(Json(json!({
        "name": "wasmline-ui",
        "version": env!("CARGO_PKG_VERSION"),
        "dataDir": state.config.data_dir,
        "cacheDir": state.config.cache_dir,
        "wasmlineHome": state.config.wasmline_home,
        "offline": state.config.offline,
        "buildHost": state.config.build_host,
        "authEnabled": state.config.auth_token.is_some(),
        "signingConfigured": state.config.signing_key.is_some(),
        "trustedKeyCount": trusted_key_count,
        "catalog": {
            "currentWasmlineVersion": state.catalog.current_wasmline_version,
            "minimumSupportedWasmlineVersion": state.catalog.minimum_supported_wasmline_version,
            "generations": state.catalog.ranges.len(),
            "profiles": state.lock.profiles.len(),
        },
        "jobs": {
            "total": stats.jobs.total,
            "succeeded": stats.jobs.succeeded,
            "failed": stats.jobs.failed,
            "active": stats.jobs.active,
        },
        "artifacts": {
            "count": stats.artifacts.total,
            "bytes": stats.artifacts.bytes,
            "bytesOnDisk": artifact_bytes_on_disk,
        },
        "packages": stats.packages,
        "compilers": {
            "installedAssets": installed_assets,
            "totalAssets": total_assets,
            "cacheBytes": cache_bytes,
        },
    })))
}
