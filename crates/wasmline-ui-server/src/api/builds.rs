use std::convert::Infallible;

use axum::extract::{Multipart, Path, State};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::stream::{self, StreamExt};
use serde_json::{json, Value};

use crate::build::{self, BuildRequest};
use crate::db;
use crate::state::{AppState, LogEvent};
use super::error::{ApiError, ApiResult};
use super::upload::{read_multipart, require_file};

pub async fn builds_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let jobs = db::jobs::list(&state.pool, 200).await?;
    Ok(Json(json!({ "jobs": jobs })))
}

pub async fn build_create(State(state): State<AppState>, multipart: Multipart) -> ApiResult<Json<Value>> {
    let input = read_multipart(multipart, Some("request")).await?;
    let file = require_file(input.file)?;
    if !wasmline_ui_core::wasm::is_wasm_binary(&file.bytes) {
        return Err(ApiError::bad_request("uploaded file is not a WebAssembly binary"));
    }
    let request: BuildRequest = match input.text {
        Some(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw)?,
        _ => BuildRequest::default(),
    };
    let job = build::submit_job(&state, file.file_name, &file.bytes, &request).await.map_err(ApiError::internal)?;
    Ok(Json(serde_json::to_value(job)?))
}

pub async fn build_get(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let job = db::jobs::get(&state.pool, &id).await?.ok_or_else(|| ApiError::not_found("build job not found"))?;
    Ok(Json(serde_json::to_value(job)?))
}

fn persisted_log_lines(logs: &str) -> Vec<String> {
    logs.lines().map(str::to_string).collect()
}

fn log_event(line: String) -> Result<Event, Infallible> {
    Ok(Event::default().event("log").data(line))
}

pub async fn build_logs_stream(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Response> {
    let job = db::jobs::get(&state.pool, &id).await?.ok_or_else(|| ApiError::not_found("build job not found"))?;
    let initial = stream::iter(persisted_log_lines(job.logs.as_deref().unwrap_or("")).into_iter().map(log_event));
    let receiver = state.logs_tx.subscribe();
    // The response owns its receiver. Dropping/disconnecting the response drops
    // it directly; there is no detached broadcast-to-mpsc relay waiting forever.
    let live = stream::unfold(receiver, move |mut receiver| {
        let id = id.clone();
        async move {
            loop {
                match receiver.recv().await {
                    Ok(LogEvent { job_id, line, .. }) if job_id == id => return Some((log_event(line), receiver)),
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => return None,
                }
            }
        }
    });
    Ok(Sse::new(initial.chain(live)).keep_alive(KeepAlive::default()).into_response())
}

pub async fn build_cancel(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    build::cancel_job(&state, &id).await.map_err(ApiError::internal)?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn build_retry(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let job = build::retry_job(&state, &id).await.map_err(|error| ApiError::bad_request(error.to_string()))?;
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
        let response = Sse::new(stream::iter(lines.into_iter().map(log_event))).into_response();
        assert_eq!(response.headers()[header::CONTENT_TYPE], "text/event-stream");
        let bytes = axum::body::to_bytes(response.into_body(), 4096).await.unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(text, "event: log\ndata: first\n\nevent: log\ndata: second\n\n");
    }
}
