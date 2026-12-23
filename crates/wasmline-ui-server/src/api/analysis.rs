use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use wasmline_ui_core::compiler::AotCompileOptions;
use wasmline_ui_core::wasm::{
    analyze_wasm, build_size_analysis, disassemble_function, disassemble_module, preflight_check,
    render_disassembly_text, AnalysisReport, WasmAnalysis,
};

use super::error::{ApiError, ApiResult};
use super::upload::{read_multipart, require_file};
use crate::state::AppState;
use crate::{db, storage};

async fn stored_report(
    state: &AppState,
    sha256: &str,
    stored: db::analyses::StoredAnalysis,
) -> ApiResult<AnalysisReport> {
    let wasm: WasmAnalysis = serde_json::from_str(&stored.wasm_json)?;
    let size = serde_json::from_str(&stored.size_json)?;
    let artifacts = db::artifacts::for_input(&state.pool, sha256, wasm.file_size).await?;
    let diagnostics = preflight_check(&wasm, &AotCompileOptions::default());
    Ok(AnalysisReport {
        wasm,
        size,
        artifacts,
        diagnostics,
    })
}

async fn analyze_and_store(state: &AppState, bytes: Vec<u8>) -> ApiResult<Json<Value>> {
    let (wasm, size, diagnostics) = tokio::task::spawn_blocking(move || {
        let wasm = analyze_wasm(&bytes).map_err(|error| error.to_string())?;
        let size = build_size_analysis(&wasm);
        let diagnostics = preflight_check(&wasm, &AotCompileOptions::default());
        Ok::<_, String>((wasm, size, diagnostics))
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::bad_request)?;
    let artifacts = db::artifacts::for_input(&state.pool, &wasm.sha256, wasm.file_size).await?;
    db::analyses::store(
        &state.pool,
        &wasm.sha256,
        &serde_json::to_string(&wasm)?,
        &serde_json::to_string(&size)?,
    )
    .await?;
    Ok(Json(serde_json::to_value(AnalysisReport {
        wasm,
        size,
        artifacts,
        diagnostics,
    })?))
}

pub async fn analyze_upload(
    State(state): State<AppState>,
    multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let input = read_multipart(multipart, None).await?;
    analyze_and_store(&state, require_file(input.file)?.bytes).await
}

pub async fn analyze_artifact(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let artifact = db::artifacts::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    // Artifact comparison and cached analysis always refer to the original input
    // Wasm. Never feed CWASM/PWASM bytes into wasmparser.
    if let Some(input_sha) = &artifact.source_input_sha256 {
        if let Ok(Some(stored)) = db::analyses::get(&state.pool, input_sha).await {
            return Ok(Json(serde_json::to_value(
                stored_report(&state, input_sha, stored).await?,
            )?));
        }
    }
    let source_job = artifact
        .source_job
        .ok_or_else(|| ApiError::not_found("artifact has no source build job"))?;
    let input_path = storage::job_input_path(&state.config, &source_job)
        .map_err(|_| ApiError::not_found("source input wasm is no longer available"))?;
    let bytes = tokio::fs::read(&input_path)
        .await
        .map_err(|_| ApiError::not_found("source input wasm is no longer available"))?;
    analyze_and_store(&state, bytes).await
}

pub async fn analysis_get(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let stored = db::analyses::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("analysis not found"))?;
    Ok(Json(serde_json::to_value(
        stored_report(&state, &sha256, stored).await?,
    )?))
}

pub async fn analyses_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let analyses = db::analyses::list_summaries(&state.pool, 100).await?;
    Ok(Json(json!({ "analyses": analyses })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DisasmQuery {
    pub max_ops: Option<usize>,
}

/// Resolves original Wasm bytes on disk for a given SHA-256 (either RAW_WASM artifact or job input).
async fn load_wasm_bytes_for_sha(state: &AppState, sha256: &str) -> Option<Vec<u8>> {
    if let Ok(Some(artifact)) = db::artifacts::get(&state.pool, sha256).await {
        if artifact.format == "RAW_WASM" {
            if let Ok(path) = storage::artifact_path(
                &state.config,
                &artifact.relative_path,
                &artifact.sha256,
                &artifact.format,
            ) {
                if let Ok(bytes) = tokio::fs::read(&path).await {
                    return Some(bytes);
                }
            }
        }
    }
    if let Ok(jobs) = db::jobs::list_filtered(&state.pool, None, Some(sha256), 10, 0).await {
        for job in jobs {
            if job.input_sha256 == sha256 {
                if let Ok(path) = storage::job_input_path(&state.config, &job.id) {
                    if let Ok(bytes) = tokio::fs::read(&path).await {
                        return Some(bytes);
                    }
                }
            }
        }
    }
    None
}

pub async fn analysis_function_disasm(
    State(state): State<AppState>,
    Path((sha256, index)): Path<(String, u32)>,
    Query(query): Query<DisasmQuery>,
) -> ApiResult<Json<Value>> {
    let bytes = load_wasm_bytes_for_sha(&state, &sha256)
        .await
        .ok_or_else(|| {
            ApiError::not_found(
                "original Wasm bytes are not retained on disk for this analysis (upload via Build Center or retain RAW_WASM to disassemble)",
            )
        })?;
    let max_ops = query.max_ops.unwrap_or(5_000).clamp(50, 20_000);
    let disasm = tokio::task::spawn_blocking(move || {
        disassemble_function(&bytes, index, max_ops).map_err(|e| e.to_string())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::not_found)?;
    Ok(Json(serde_json::to_value(disasm)?))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ModuleDisasmQuery {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub max_ops_per_fn: Option<usize>,
    pub max_total_ops: Option<usize>,
}

pub async fn analysis_module_disasm(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
    Query(query): Query<ModuleDisasmQuery>,
) -> ApiResult<Json<Value>> {
    let bytes = load_wasm_bytes_for_sha(&state, &sha256)
        .await
        .ok_or_else(|| {
            ApiError::not_found(
                "original Wasm bytes are not retained on disk for this analysis (upload via Build Center or retain RAW_WASM to disassemble)",
            )
        })?;
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(20).clamp(1, 200);
    let max_ops_per_fn = query.max_ops_per_fn.unwrap_or(1_500).clamp(50, 20_000);
    let max_total_ops = query.max_total_ops.unwrap_or(25_000).clamp(100, 150_000);
    let module = tokio::task::spawn_blocking(move || {
        disassemble_module(&bytes, offset, limit, max_ops_per_fn, max_total_ops)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::bad_request)?;
    Ok(Json(serde_json::to_value(module)?))
}

pub async fn analysis_module_disasm_export(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
    Query(query): Query<ModuleDisasmQuery>,
) -> ApiResult<Response> {
    let bytes = load_wasm_bytes_for_sha(&state, &sha256)
        .await
        .ok_or_else(|| {
            ApiError::not_found(
                "original Wasm bytes are not retained on disk for this analysis (upload via Build Center or retain RAW_WASM to disassemble)",
            )
        })?;
    let max_ops_per_fn = query.max_ops_per_fn.unwrap_or(20_000).clamp(50, 20_000);
    let max_total_ops = query.max_total_ops.unwrap_or(500_000).clamp(1_000, 500_000);
    let sha_copy = sha256.clone();
    let text = tokio::task::spawn_blocking(move || {
        let module = disassemble_module(&bytes, 0, 5_000, max_ops_per_fn, max_total_ops)
            .map_err(|e| e.to_string())?;
        Ok::<_, String>(render_disassembly_text(&module, Some(&sha_copy)))
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::bad_request)?;

    let short_sha = &sha256[..sha256.len().min(12)];
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"wasm-disasm-{short_sha}.wat.txt\""),
        )
        .header(header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(text))
        .map_err(ApiError::internal)?;
    Ok(response)
}
