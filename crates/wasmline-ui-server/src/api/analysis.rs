use axum::extract::{Multipart, Path, State};
use axum::Json;
use serde_json::Value;
use wasmline_ui_core::wasm::{analyze_wasm, build_size_analysis, AnalysisReport};

use crate::{db, storage, state::AppState};
use super::error::{ApiError, ApiResult};
use super::upload::{read_multipart, require_file};

async fn stored_report(state: &AppState, sha256: &str, stored: db::analyses::StoredAnalysis) -> ApiResult<AnalysisReport> {
    let wasm: wasmline_ui_core::wasm::WasmAnalysis = serde_json::from_str(&stored.wasm_json)?;
    let size = serde_json::from_str(&stored.size_json)?;
    let artifacts = db::artifacts::for_input(&state.pool, sha256, wasm.file_size).await?;
    Ok(AnalysisReport { wasm, size, artifacts })
}

async fn analyze_and_store(state: &AppState, bytes: Vec<u8>) -> ApiResult<Json<Value>> {
    let (wasm, size) = tokio::task::spawn_blocking(move || {
        let wasm = analyze_wasm(&bytes).map_err(|error| error.to_string())?;
        let size = build_size_analysis(&wasm);
        Ok::<_, String>((wasm, size))
    }).await.map_err(ApiError::internal)?.map_err(ApiError::bad_request)?;
    let artifacts = db::artifacts::for_input(&state.pool, &wasm.sha256, wasm.file_size).await?;
    db::analyses::store(&state.pool, &wasm.sha256, &serde_json::to_string(&wasm)?, &serde_json::to_string(&size)?).await?;
    Ok(Json(serde_json::to_value(AnalysisReport { wasm, size, artifacts })?))
}

pub async fn analyze_upload(State(state): State<AppState>, multipart: Multipart) -> ApiResult<Json<Value>> {
    let input = read_multipart(multipart, None).await?;
    analyze_and_store(&state, require_file(input.file)?.bytes).await
}

pub async fn analyze_artifact(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256).await?.ok_or_else(|| ApiError::not_found("artifact not found"))?;
    // Artifact comparison and cached analysis always refer to the original input
    // Wasm. Never feed CWASM/PWASM bytes into wasmparser.
    if let Some(input_sha) = &artifact.source_input_sha256 {
        if let Ok(Some(stored)) = db::analyses::get(&state.pool, input_sha).await {
            return Ok(Json(serde_json::to_value(stored_report(&state, input_sha, stored).await?)?));
        }
    }
    let source_job = artifact.source_job.ok_or_else(|| ApiError::not_found("artifact has no source build job"))?;
    let input_path = storage::job_input_path(&state.config, &source_job)
        .map_err(|_| ApiError::not_found("source input wasm is no longer available"))?;
    let bytes = tokio::fs::read(&input_path).await.map_err(|_| ApiError::not_found("source input wasm is no longer available"))?;
    analyze_and_store(&state, bytes).await
}

pub async fn analysis_get(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Json<Value>> {
    let stored = db::analyses::get(&state.pool, &sha256).await?.ok_or_else(|| ApiError::not_found("analysis not found"))?;
    Ok(Json(serde_json::to_value(stored_report(&state, &sha256, stored).await?)?))
}
