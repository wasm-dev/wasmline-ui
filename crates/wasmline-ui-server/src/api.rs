use std::collections::BTreeSet;
use std::convert::Infallible;

use axum::body::Body;
use axum::extract::{Multipart, Path, Query, Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::stream::{self, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::Row;

use wasmline_ui_core::aot::{
    compiler_asset_for, generation_for_version, profile_matrix, validate_lock,
};
use wasmline_ui_core::EngineKind;
use wasmline_ui_core::manifest::{public_key_hex, sign_manifest};
use wasmline_ui_core::wasm::{
    analyze_wasm, build_size_analysis, ArtifactSizeEntry, AnalysisReport,
};
use wasmline_ui_proto::WasmlineManifest;

use crate::build::{
    self, BuildRecord, BuildRequest, SignManifestRequest, fetch_job, fetch_jobs,
};
use crate::compiler_cache::{cache_dir, ensure_compiler, executable_path, is_installed, remove_compiler};
use crate::db::now_rfc3339;
use crate::github;
use crate::state::{AppState, LogEvent};
use crate::wlm::inspect_wlm_bytes;

pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    fn internal(error: impl std::fmt::Display) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, format!("{error:#}"))
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::internal(error)
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        Self::bad_request(error.to_string())
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::internal(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

pub async fn auth_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(expected) = &state.config.auth_token {
        let authorized = request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(|token| token == expected)
            .unwrap_or(false);
        if !authorized {
            return ApiError::new(StatusCode::UNAUTHORIZED, "unauthorized").into_response();
        }
    }
    next.run(request).await
}

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "wasmline-ui",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub async fn status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let job_counts = sqlx::query(
        "SELECT COUNT(*) AS total, COALESCE(SUM(CASE WHEN status = 'succeeded' THEN 1 ELSE 0 END), 0) AS succeeded, COALESCE(SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END), 0) AS failed, COALESCE(SUM(CASE WHEN status IN ('queued','running') THEN 1 ELSE 0 END), 0) AS active FROM jobs",
    )
    .fetch_one(&state.pool)
    .await?;
    let artifact_stats = sqlx::query("SELECT COUNT(*) AS total, COALESCE(SUM(size_bytes), 0) AS bytes FROM artifacts")
        .fetch_one(&state.pool)
        .await?;
    let package_count: i64 = sqlx::query("SELECT COUNT(*) AS total FROM packages")
        .fetch_one(&state.pool)
        .await?
        .get("total");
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
    let cache_bytes = crate::compiler_cache::directory_size(&state.config.cache_dir);
    let artifact_bytes_on_disk = crate::compiler_cache::directory_size(&state.config.artifacts_dir);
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
        "trustedKeyCount": state.config.trusted_public_keys.len(),
        "catalog": {
            "currentWasmlineVersion": state.catalog.current_wasmline_version,
            "minimumSupportedWasmlineVersion": state.catalog.minimum_supported_wasmline_version,
            "generations": state.catalog.ranges.len(),
            "profiles": state.lock.profiles.len(),
        },
        "jobs": {
            "total": job_counts.get::<i64, _>("total"),
            "succeeded": job_counts.get::<i64, _>("succeeded"),
            "failed": job_counts.get::<i64, _>("failed"),
            "active": job_counts.get::<i64, _>("active"),
        },
        "artifacts": {
            "count": artifact_stats.get::<i64, _>("total"),
            "bytes": artifact_stats.get::<i64, _>("bytes"),
            "bytesOnDisk": artifact_bytes_on_disk,
        },
        "packages": package_count,
        "compilers": {
            "installedAssets": installed_assets,
            "totalAssets": total_assets,
            "cacheBytes": cache_bytes,
        },
    })))
}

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

fn profile_entries_json(state: &AppState) -> Vec<Value> {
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

pub async fn profiles(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "buildHost": state.config.build_host,
        "profiles": profile_entries_json(&state),
    })))
}

pub async fn compilers_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let mut assets = Vec::new();
    for entry in profile_entries_json(&state) {
        let profile = entry.get("profile").cloned().unwrap_or(Value::Null);
        let profile_id = profile.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        if let Some(list) = entry.get("assets").and_then(Value::as_array) {
            for asset in list {
                let mut item = asset.clone();
                if let Value::Object(map) = &mut item {
                    map.insert("profile".into(), profile.clone());
                    map.insert("profileId".into(), Value::String(profile_id.clone()));
                }
                assets.push(item);
            }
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
        "catalog": state.catalog,
        "profiles": state.lock.profiles,
    })))
}

pub async fn builds_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let jobs = fetch_jobs(&state, 200).await?;
    Ok(Json(json!({ "jobs": jobs })))
}

pub async fn build_create(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut file: Option<(String, Vec<u8>)> = None;
    let mut request_raw: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let file_name = field.file_name().unwrap_or("input.wasm").to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            file = Some((file_name, bytes.to_vec()));
        } else if name == "request" {
            request_raw = Some(
                field
                    .text()
                    .await
                    .map_err(|error| ApiError::bad_request(format!("reading request field failed: {error}")))?,
            );
        }
    }
    let (file_name, bytes) = file.ok_or_else(|| ApiError::bad_request("multipart field 'file' is required"))?;
    if bytes.len() < 8 || &bytes[..4] != b"\0asm" {
        return Err(ApiError::bad_request("uploaded file is not a WebAssembly binary"));
    }
    let request: BuildRequest = match request_raw {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw)?,
        _ => BuildRequest::default(),
    };
    let job = build::create_job(&state, file_name, &bytes, &request)
        .await
        .map_err(|error| ApiError::internal(error))?;
    let path = state.config.jobs_dir.join(&job.id).join("input.wasm");
    build::spawn_build_job(state.clone(), job.id.clone(), path, request);
    Ok(Json(serde_json::to_value(job)?))
}

pub async fn build_get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let job = fetch_job(&state, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    Ok(Json(serde_json::to_value(job)?))
}

pub async fn build_logs_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    let job = fetch_job(&state, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    let initial_lines = job
        .logs
        .unwrap_or_default()
        .lines()
        .map(|line| line.to_string())
        .collect::<Vec<_>>();
    let mut receiver = state.logs_tx.subscribe();
    let (tx, rx) = tokio::sync::mpsc::channel::<String>(256);
    let job_id = id.clone();
    tokio::spawn(async move {
        loop {
            match receiver.recv().await {
                Ok(LogEvent { job_id: event_job, line, .. }) if event_job == job_id => {
                    if tx.send(line).await.is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            }
        }
    });
    let initial = stream::iter(initial_lines.into_iter().map(|line| {
        Ok::<Event, Infallible>(Event::default().event("log").data(line))
    }));
    let live = stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|line| {
            (
                Ok::<Event, Infallible>(Event::default().event("log").data(line)),
                rx,
            )
        })
    });
    let sse = Sse::new(initial.chain(live)).keep_alive(KeepAlive::default());
    Ok(sse.into_response())
}

pub async fn build_cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    build::cancel_job(&state, &id)
        .await
        .map_err(|error| ApiError::internal(error))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn build_retry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let job = build::retry_job(&state, &id)
        .await
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    Ok(Json(serde_json::to_value(job)?))
}

fn artifact_row_to_json(row: &sqlx::sqlite::SqliteRow) -> Value {
    let sha256: String = row.get("sha256");
    json!({
        "sha256": sha256,
        "sizeBytes": row.get::<i64, _>("size_bytes"),
        "format": row.get::<String, _>("format"),
        "backend": row.get::<Option<String>, _>("backend"),
        "profileId": row.get::<Option<String>, _>("profile_id"),
        "requestedTarget": row.get::<Option<String>, _>("requested_target"),
        "normalizedTarget": row.get::<Option<String>, _>("normalized_target"),
        "sourceJob": row.get::<Option<String>, _>("source_job"),
        "sourceInputSha256": row.get::<Option<String>, _>("source_input_sha256"),
        "relativePath": row.get::<String, _>("relative_path"),
        "createdAt": row.get::<String, _>("created_at"),
        "downloadUrl": format!("/api/artifacts/{}/download", row.get::<String, _>("sha256")),
    })
}

pub async fn artifacts_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at FROM artifacts ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    let artifacts = rows.iter().map(artifact_row_to_json).collect::<Vec<_>>();
    Ok(Json(json!({ "artifacts": artifacts })))
}

pub async fn artifact_get(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let row = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at FROM artifacts WHERE sha256 = ?1",
    )
    .bind(&sha256)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    Ok(Json(artifact_row_to_json(&row)))
}

fn artifact_path(config: &crate::config::Config, relative_path: &str, sha256: &str, format: &str) -> std::path::PathBuf {
    let normalized = relative_path.trim_start_matches('/');
    let candidate = config.data_dir.join(normalized);
    if candidate.is_file() {
        return candidate;
    }
    let extension = match format {
        "RAW_WASM" => "wasm",
        "CWASM" => "cwasm",
        "PWASM" => "pwasm",
        _ => "bin",
    };
    config
        .artifacts_dir
        .join("sha256")
        .join(sha256.get(0..2).unwrap_or("00"))
        .join(format!("{sha256}.{extension}"))
}

pub async fn artifact_download(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Response> {
    let row = sqlx::query("SELECT relative_path, format FROM artifacts WHERE sha256 = ?1")
        .bind(&sha256)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let relative_path: String = row.get("relative_path");
    let format: String = row.get("format");
    let path = artifact_path(&state.config, &relative_path, &sha256, &format);
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found("artifact file is missing from the content store"))?;
    let extension = match format.as_str() {
        "RAW_WASM" => "wasm",
        "CWASM" => "cwasm",
        "PWASM" => "pwasm",
        _ => "bin",
    };
    let filename = format!("{sha256}.{extension}");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\""))
        .body(Body::from(bytes))
        .map_err(|error| ApiError::internal(error))
}

pub async fn artifact_delete(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let row = sqlx::query("SELECT relative_path, format FROM artifacts WHERE sha256 = ?1")
        .bind(&sha256)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let relative_path: String = row.get("relative_path");
    let format: String = row.get("format");
    let path = artifact_path(&state.config, &relative_path, &sha256, &format);
    let _ = tokio::fs::remove_file(&path).await;
    sqlx::query("DELETE FROM artifacts WHERE sha256 = ?1")
        .bind(&sha256)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn analysis_artifacts(state: &AppState, input_sha256: &str, input_size: u64) -> ApiResult<Vec<ArtifactSizeEntry>> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, normalized_target FROM artifacts WHERE source_input_sha256 = ?1 ORDER BY size_bytes DESC",
    )
    .bind(input_sha256)
    .fetch_all(&state.pool)
    .await?;
    let entries = rows
        .iter()
        .map(|row| {
            let size_bytes = row.get::<i64, _>("size_bytes").max(0) as u64;
            ArtifactSizeEntry {
                sha256: row.get("sha256"),
                size_bytes,
                format: row.get("format"),
                backend: row.get("backend"),
                profile_id: row.get("profile_id"),
                target: row.get("normalized_target"),
                relative_path: None,
                ratio_to_input: if input_size > 0 {
                    Some(size_bytes as f64 / input_size as f64)
                } else {
                    None
                },
            }
        })
        .collect();
    Ok(entries)
}

async fn analyze_and_store(state: &AppState, bytes: Vec<u8>) -> ApiResult<Json<Value>> {
    let analysis = tokio::task::spawn_blocking(move || {
        let wasm = analyze_wasm(&bytes).map_err(|error| error.to_string())?;
        let size = build_size_analysis(&wasm);
        Ok::<_, String>((wasm, size))
    })
    .await
    .map_err(|error| ApiError::internal(error))?
    .map_err(|error| ApiError::bad_request(error))?;
    let (wasm, size) = analysis;
    let artifacts = analysis_artifacts(state, &wasm.sha256, wasm.file_size).await?;
    let report = AnalysisReport {
        wasm: wasm.clone(),
        size: size.clone(),
        artifacts,
    };
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO analyses (sha256, wasm_json, size_json, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(sha256) DO UPDATE SET wasm_json = excluded.wasm_json, size_json = excluded.size_json, created_at = excluded.created_at",
    )
    .bind(&wasm.sha256)
    .bind(serde_json::to_string(&wasm)?)
    .bind(serde_json::to_string(&size)?)
    .bind(&now)
    .execute(&state.pool)
    .await?;
    Ok(Json(serde_json::to_value(report)?))
}

pub async fn analyze_upload(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        if field.name() == Some("file") {
            let data = field
                .bytes()
                .await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            bytes = Some(data.to_vec());
        }
    }
    let bytes = bytes.ok_or_else(|| ApiError::bad_request("multipart field 'file' is required"))?;
    analyze_and_store(&state, bytes).await
}

pub async fn analyze_artifact(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let row = sqlx::query("SELECT source_job, source_input_sha256 FROM artifacts WHERE sha256 = ?1")
        .bind(&sha256)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("artifact not found"))?;
    let source_job: Option<String> = row.get("source_job");
    let input_sha256: Option<String> = row.get("source_input_sha256");
    if let Some(input_sha) = input_sha256 {
        if let Ok(Some(existing)) = sqlx::query("SELECT wasm_json, size_json FROM analyses WHERE sha256 = ?1")
            .bind(&input_sha)
            .fetch_optional(&state.pool)
            .await
        {
            let wasm_json: String = existing.get("wasm_json");
            let size_json: String = existing.get("size_json");
            let wasm: wasmline_ui_core::wasm::WasmAnalysis = serde_json::from_str(&wasm_json)?;
            let size: wasmline_ui_core::wasm::SizeAnalysis = serde_json::from_str(&size_json)?;
            let artifacts = analysis_artifacts(&state, &input_sha, wasm.file_size).await?;
            return Ok(Json(serde_json::to_value(AnalysisReport { wasm, size, artifacts })?));
        }
    }
    let source_job = source_job.ok_or_else(|| ApiError::not_found("artifact has no source build job"))?;
    let input_path = state.config.jobs_dir.join(&source_job).join("input.wasm");
    let bytes = tokio::fs::read(&input_path)
        .await
        .map_err(|_| ApiError::not_found("source input wasm is no longer available"))?;
    analyze_and_store(&state, bytes).await
}

pub async fn analysis_get(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let row = sqlx::query("SELECT wasm_json, size_json FROM analyses WHERE sha256 = ?1")
        .bind(&sha256)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("analysis not found"))?;
    let wasm_json: String = row.get("wasm_json");
    let size_json: String = row.get("size_json");
    let wasm: wasmline_ui_core::wasm::WasmAnalysis = serde_json::from_str(&wasm_json)?;
    let size: wasmline_ui_core::wasm::SizeAnalysis = serde_json::from_str(&size_json)?;
    let artifacts = analysis_artifacts(&state, &sha256, wasm.file_size).await?;
    Ok(Json(serde_json::to_value(AnalysisReport {
        wasm,
        size,
        artifacts,
    })?))
}

pub async fn wlm_inspect(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut url: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let data = field
                .bytes()
                .await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            file_bytes = Some(data.to_vec());
        } else if name == "url" {
            url = Some(field.text().await.unwrap_or_default());
        }
    }
    if let Some(bytes) = file_bytes {
        return Ok(Json(inspect_wlm_bytes(&state, &bytes)));
    }
    if let Some(url) = url.filter(|value| !value.trim().is_empty()) {
        let resolved = github::resolve_github(&state, &url)
            .await
            .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
        return Ok(Json(json!({ "source": "github", "github": resolved })));
    }
    Err(ApiError::bad_request("provide a manifest.wlm file or a GitHub URL"))
}

pub async fn wlm_sign(
    State(state): State<AppState>,
    Json(request): Json<SignManifestRequest>,
) -> ApiResult<Json<Value>> {
    let signing_key = state
        .config
        .signing_key
        .clone()
        .ok_or_else(|| ApiError::bad_request("signing key is not configured (set WASMLINE_UI_SIGNING_KEY or --signing-key)"))?;
    let job = fetch_job(&state, &request.build_id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    let record_value = job
        .record
        .ok_or_else(|| ApiError::bad_request("build job did not produce a build record"))?;
    let record: BuildRecord = serde_json::from_value(record_value)?;
    let manifest = WasmlineManifest {
        plugin_id: request.plugin_id.clone(),
        version: request.version.clone(),
        version_code: request.version_code.unwrap_or(1),
        display_name: request.display_name.clone(),
        author: request.author.clone(),
        description: request.description.clone(),
        icon_url: request.icon_url.clone(),
        home_page_url: request.home_page_url.clone(),
        build_timestamp: request
            .build_timestamp
            .unwrap_or_else(|| chrono::Utc::now().timestamp_millis()),
        metadata: request.metadata.clone().unwrap_or_default(),
        runtime_contract: Some(
            build::runtime_contract_to_proto(&record.runtime_contract)
                .map_err(|error| ApiError::bad_request(error.to_string()))?,
        ),
        aot_compatibility_profiles: record
            .resolved_profiles
            .iter()
            .map(build::profile_to_proto)
            .collect(),
        artifact_targets: record.artifact_targets.iter().map(|target| target.to_proto()).collect(),
    };
    let bytes = sign_manifest(&manifest, &signing_key, request.public_key_id.as_deref())
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let sha256 = hex::encode(Sha256::digest(&bytes));
    let destination = state.config.packages_dir.join(format!("{sha256}.wlm"));
    tokio::fs::write(&destination, &bytes)
        .await
        .map_err(|error| ApiError::internal(error))?;
    let public_key = public_key_hex(&signing_key)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let report = inspect_wlm_bytes(&state, &bytes);
    let now = now_rfc3339();
    let relative_path = format!("packages/{sha256}.wlm");
    sqlx::query(
        "INSERT OR REPLACE INTO packages (sha256, size_bytes, plugin_id, version, report_json, relative_path, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )
    .bind(&sha256)
    .bind(bytes.len() as i64)
    .bind(&request.plugin_id)
    .bind(&request.version)
    .bind(serde_json::to_string(&report)?)
    .bind(&relative_path)
    .bind(&now)
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({
        "sha256": sha256,
        "sizeBytes": bytes.len(),
        "pluginId": request.plugin_id,
        "version": request.version,
        "publicKeyHex": public_key,
        "publicKeyId": request.public_key_id,
        "downloadUrl": format!("/api/wlm/packages/{sha256}/download"),
        "report": report,
    })))
}

pub async fn packages_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, plugin_id, version, report_json, relative_path, created_at FROM packages ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    let packages = rows
        .iter()
        .map(|row| {
            let report_json: String = row.get("report_json");
            json!({
                "sha256": row.get::<String, _>("sha256"),
                "sizeBytes": row.get::<i64, _>("size_bytes"),
                "pluginId": row.get::<Option<String>, _>("plugin_id"),
                "version": row.get::<Option<String>, _>("version"),
                "relativePath": row.get::<String, _>("relative_path"),
                "createdAt": row.get::<String, _>("created_at"),
                "report": serde_json::from_str::<Value>(&report_json).unwrap_or(Value::Null),
                "downloadUrl": format!("/api/wlm/packages/{}/download", row.get::<String, _>("sha256")),
            })
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({ "packages": packages })))
}

pub async fn package_download(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Response> {
    let path = state.config.packages_dir.join(format!("{sha256}.wlm"));
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found("package not found"))?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_DISPOSITION, "attachment; filename=\"manifest.wlm\"")
        .body(Body::from(bytes))
        .map_err(|error| ApiError::internal(error))
}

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

pub async fn settings_get(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let stored: Option<String> = sqlx::query_scalar("SELECT value FROM settings WHERE key = 'ui'")
        .fetch_optional(&state.pool)
        .await?;
    let ui_settings: Value = stored
        .and_then(|value| serde_json::from_str(&value).ok())
        .unwrap_or_else(|| json!({}));
    Ok(Json(json!({
        "service": {
            "name": "wasmline-ui",
            "version": env!("CARGO_PKG_VERSION"),
            "buildHost": state.config.build_host,
            "offline": state.config.offline,
            "authEnabled": state.config.auth_token.is_some(),
            "signingConfigured": state.config.signing_key.is_some(),
            "trustedKeyCount": state.config.trusted_public_keys.len(),
        },
        "paths": {
            "wasmlineHome": state.config.wasmline_home,
            "dataDir": state.config.data_dir,
            "cacheDir": state.config.cache_dir,
            "artifactsDir": state.config.artifacts_dir,
            "packagesDir": state.config.packages_dir,
        },
        "ui": ui_settings,
    })))
}

pub async fn settings_put(
    State(state): State<AppState>,
    Json(value): Json<Value>,
) -> ApiResult<Json<Value>> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES ('ui', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(serde_json::to_string(&value)?)
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "ok": true, "ui": value })))
}
