use std::collections::BTreeSet;
use std::convert::Infallible;
use std::io::{Cursor, Write};

use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::stream::{self, StreamExt};
use serde::Deserialize;
use serde_json::{json, Value};

use super::error::{ApiError, ApiResult};
use super::upload::{read_multipart, require_file};
use crate::build::{self, BuildRecord, BuildRequest};
use crate::state::{AppState, LogEvent};
use crate::{db, storage};

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BuildsListQuery {
    pub status: Option<String>,
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub async fn builds_list(
    State(state): State<AppState>,
    Query(query): Query<BuildsListQuery>,
) -> ApiResult<Json<Value>> {
    let limit = query.limit.unwrap_or(200);
    let offset = query.offset.unwrap_or(0);
    let jobs = db::jobs::list_filtered(
        &state.pool,
        query.status.as_deref(),
        query.q.as_deref(),
        limit,
        offset,
    )
    .await?;
    Ok(Json(json!({ "jobs": jobs })))
}

pub async fn build_create(
    State(state): State<AppState>,
    multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let input = read_multipart(multipart, Some("request")).await?;
    let file = require_file(input.file)?;
    if !wasmline_ui_core::wasm::is_wasm_binary(&file.bytes) {
        return Err(ApiError::bad_request(
            "uploaded file is not a WebAssembly binary",
        ));
    }
    let request: BuildRequest = match input.text {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw)?,
        _ => BuildRequest::default(),
    };
    let job = build::submit_job(&state, file.file_name, &file.bytes, &request)
        .await
        .map_err(ApiError::internal)?;
    db::audit::record(
        &state.pool,
        "build.create",
        "job",
        Some(&job.id),
        "ok",
        Some(json!({ "inputName": job.input_name, "inputSize": job.input_size })),
    )
    .await;
    Ok(Json(serde_json::to_value(job)?))
}

pub async fn build_batch_create(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut request_raw: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" || name == "files" {
            let file_name = field.file_name().unwrap_or("input.wasm").to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            if !wasmline_ui_core::wasm::is_wasm_binary(&bytes) {
                return Err(ApiError::bad_request(format!(
                    "uploaded file '{file_name}' is not a WebAssembly binary"
                )));
            }
            files.push((file_name, bytes.to_vec()));
        } else if name == "request" {
            request_raw = Some(
                field
                    .text()
                    .await
                    .map_err(|error| ApiError::bad_request(format!("reading request field failed: {error}")))?,
            );
        }
    }
    if files.is_empty() {
        return Err(ApiError::bad_request(
            "at least one .wasm file is required in 'files' or 'file'",
        ));
    }
    if files.len() > 25 {
        return Err(ApiError::bad_request("batch build accepts at most 25 files"));
    }
    let request: BuildRequest = match request_raw {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw)?,
        _ => BuildRequest::default(),
    };
    let batch_id = uuid::Uuid::new_v4().to_string();
    let mut jobs = Vec::with_capacity(files.len());
    for (file_name, bytes) in files {
        let job = build::submit_job(&state, file_name, &bytes, &request)
            .await
            .map_err(ApiError::internal)?;
        jobs.push(job);
    }
    db::audit::record(
        &state.pool,
        "build.batch_create",
        "batch",
        Some(&batch_id),
        "ok",
        Some(json!({ "count": jobs.len() })),
    )
    .await;
    Ok(Json(json!({ "batchId": batch_id, "jobs": jobs })))
}

pub async fn build_get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let job = db::jobs::get(&state.pool, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    Ok(Json(serde_json::to_value(job)?))
}

pub async fn build_delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let job = db::jobs::get(&state.pool, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    if matches!(job.status.as_str(), "queued" | "running") {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "cannot delete an active build job; cancel it first",
        ));
    }
    let job_dir = state.config.jobs_dir.join(&id);
    if job_dir.exists() {
        let _ = tokio::fs::remove_dir_all(&job_dir).await;
    }
    db::jobs::delete(&state.pool, &id).await?;
    db::audit::record(
        &state.pool,
        "build.delete",
        "job",
        Some(&id),
        "ok",
        Some(json!({ "inputName": job.input_name })),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BundleQuery {
    pub layout: Option<String>,
}

fn sanitize_slug(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect()
}

pub async fn build_bundle(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<BundleQuery>,
) -> ApiResult<Response> {
    let job = db::jobs::get(&state.pool, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    let record_value = job
        .record
        .clone()
        .ok_or_else(|| ApiError::bad_request("build job has no completed build record"))?;
    let record: BuildRecord = serde_json::from_value(record_value.clone())?;

    let layout = match query.layout.as_deref().map(str::trim) {
        Some("readable") => "readable",
        _ => "standard",
    };

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();
    let mut sums = Vec::new();
    let mut index_items = Vec::new();

    let record_bytes = serde_json::to_vec_pretty(&record_value)?;
    let record_sha = storage::sha256_bytes(&record_bytes);
    sums.push(format!("{record_sha}  build-record.json"));
    seen_paths.insert("build-record.json".into());
    entries.push(("build-record.json".into(), record_bytes));

    for output in &record.compiled_outputs {
        let ext = wasmline_ui_core::aot::artifact_extension(output.format);
        let short_sha = &output.sha256[..output.sha256.len().min(8)];
        let archive_path = if layout == "readable" {
            if output.format.as_str() == "RAW_WASM" {
                format!("artifacts/raw-{short_sha}.{ext}")
            } else {
                let target_slug = sanitize_slug(if output.normalized_target.is_empty() {
                    "portable"
                } else {
                    &output.normalized_target
                });
                let backend_slug = output
                    .artifact_backend
                    .map(|b| b.as_str().to_ascii_lowercase())
                    .unwrap_or_else(|| "aot".into());
                format!("artifacts/{target_slug}-{backend_slug}-{short_sha}.{ext}")
            }
        } else {
            output.content_relative_path.trim_start_matches('/').to_string()
        };

        index_items.push(json!({
            "format": output.format.as_str(),
            "requestedTarget": output.requested_target,
            "normalizedTarget": output.normalized_target,
            "artifactBackend": output.artifact_backend.map(|b| b.as_str()),
            "aotCompatibilityProfileId": output.aot_compatibility_profile_id,
            "sha256": output.sha256,
            "sizeBytes": output.size_bytes,
            "contentRelativePath": output.content_relative_path.trim_start_matches('/'),
            "archivePath": archive_path,
        }));

        if let Ok(path) = storage::artifact_path(
            &state.config,
            &output.content_relative_path,
            &output.sha256,
            output.format.as_str(),
        ) {
            if seen_paths.insert(archive_path.clone()) {
                if let Ok(bytes) = tokio::fs::read(&path).await {
                    sums.push(format!("{}  {}", output.sha256, archive_path));
                    entries.push((archive_path, bytes));
                }
            }
        }
    }

    let index_json = json!({
        "schemaVersion": 1,
        "layout": layout,
        "buildId": job.id,
        "inputName": job.input_name,
        "inputSha256": job.input_sha256,
        "selectedAotGenerations": record.selected_aot_generations,
        "note": "Build artifacts bundle (does not contain signed manifest.wlm; sign the build to download a complete release bundle).",
        "artifacts": index_items,
    });
    let index_bytes = serde_json::to_vec_pretty(&index_json)?;
    let index_sha = storage::sha256_bytes(&index_bytes);
    sums.push(format!("{index_sha}  debug/artifact-index.json"));
    entries.push(("debug/artifact-index.json".into(), index_bytes));

    let sums_bytes = format!("{}\n", sums.join("\n")).into_bytes();
    entries.push(("SHA256SUMS".into(), sums_bytes));

    let zip_bytes = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for (name, data) in entries {
                writer.start_file(name, options)?;
                writer.write_all(&data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::internal)?;

    let short_id = &id[..id.len().min(12)];
    let suffix = if layout == "readable" { "-readable" } else { "" };
    let disposition = format!("attachment; filename=\"wasmline-build-{short_id}{suffix}.zip\"");
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/zip")
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(zip_bytes))
        .map_err(ApiError::internal)?;
    Ok(response)
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct LogStreamQuery {
    pub after: Option<i64>,
}

fn log_event_with_id(seq: i64, line: String) -> Result<Event, Infallible> {
    let mut ev = Event::default().event("log").data(line);
    if seq > 0 {
        ev = ev.id(seq.to_string());
    }
    Ok(ev)
}

fn done_event(status: String) -> Result<Event, Infallible> {
    Ok(Event::default().event("done").data(status))
}

#[cfg(test)]
fn persisted_log_lines(logs: &str) -> Vec<String> {
    logs.lines().map(str::to_string).collect()
}

pub async fn build_logs_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<LogStreamQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let after_seq = query
        .after
        .or_else(|| {
            headers
                .get("last-event-id")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.trim().parse::<i64>().ok())
        })
        .unwrap_or(0);

    // Subscribe BEFORE reading the persisted snapshot so no lines emitted during the query are missed.
    let receiver = state.logs_tx.subscribe();
    let shutdown_rx = state.shutdown_tx.subscribe();

    let job = db::jobs::get(&state.pool, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("build job not found"))?;
    let snapshot = db::jobs::list_logs_after(&state.pool, &id, after_seq).await?;
    let last_snapshot_seq = snapshot.last().map(|(seq, _)| *seq).unwrap_or(after_seq);
    let already_finished = !matches!(job.status.as_str(), "queued" | "running");
    let final_status = job.status.clone();

    let mut initial_events: Vec<Result<Event, Infallible>> = snapshot
        .into_iter()
        .map(|(seq, line)| log_event_with_id(seq, line))
        .collect();

    if already_finished {
        initial_events.push(done_event(final_status));
        return Ok(Sse::new(stream::iter(initial_events))
            .keep_alive(KeepAlive::default())
            .into_response());
    }

    let initial = stream::iter(initial_events);
    let live = stream::unfold(
        (receiver, shutdown_rx, last_snapshot_seq, false),
        move |(mut receiver, mut shutdown_rx, mut last_seq, ended)| {
            let id = id.clone();
            async move {
                if ended || *shutdown_rx.borrow() {
                    return None;
                }
                loop {
                    tokio::select! {
                        recv = receiver.recv() => {
                            match recv {
                                Ok(LogEvent { job_id, seq, line, done, .. }) if job_id == id => {
                                    if let Some(status) = done {
                                        return Some((done_event(status), (receiver, shutdown_rx, last_seq, true)));
                                    }
                                    if seq > 0 && seq <= last_seq {
                                        continue;
                                    }
                                    if seq > last_seq {
                                        last_seq = seq;
                                    }
                                    return Some((log_event_with_id(seq, line), (receiver, shutdown_rx, last_seq, false)));
                                }
                                Ok(_) => {}
                                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                                Err(_) => return None,
                            }
                        }
                        Ok(()) = shutdown_rx.changed() => {
                            if *shutdown_rx.borrow() {
                                return None;
                            }
                        }
                    }
                }
            }
        },
    );
    Ok(Sse::new(initial.chain(live))
        .keep_alive(KeepAlive::default())
        .into_response())
}

pub async fn build_cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    build::cancel_job(&state, &id)
        .await
        .map_err(ApiError::internal)?;
    db::audit::record(&state.pool, "build.cancel", "job", Some(&id), "ok", None).await;
    Ok(Json(json!({ "ok": true })))
}

pub async fn build_retry(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let job = build::retry_job(&state, &id)
        .await
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    db::audit::record(
        &state.pool,
        "build.retry",
        "job",
        Some(&job.id),
        "ok",
        Some(json!({ "previousJobId": id })),
    )
    .await;
    Ok(Json(serde_json::to_value(job)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::header;

    #[tokio::test]
    async fn replay_uses_text_log_events_in_persisted_order() {
        let lines = persisted_log_lines("first\r\nsecond\n");
        assert_eq!(lines, vec!["first", "second"]);
        let response = Sse::new(stream::iter(
            lines
                .into_iter()
                .enumerate()
                .map(|(i, line)| log_event_with_id((i + 1) as i64, line)),
        ))
        .into_response();
        assert_eq!(response.headers()[header::CONTENT_TYPE], "text/event-stream");
        let bytes = axum::body::to_bytes(response.into_body(), 4096).await.unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.contains("event: log\ndata: first\nid: 1\n\n"));
        assert!(text.contains("event: log\ndata: second\nid: 2\n\n"));
    }
}
