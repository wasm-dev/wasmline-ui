use std::sync::atomic::Ordering;

use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use super::error::{ApiError, ApiResult};
use super::maintenance::current_rss_bytes;
use crate::db;
use crate::state::AppState;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MetricsQuery {
    pub format: Option<String>,
}

pub async fn metrics(
    State(state): State<AppState>,
    Query(query): Query<MetricsQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let stats = db::stats::snapshot(&state.pool).await?;
    let (analysis_count, analysis_bytes) = db::analyses::stats(&state.pool).await?;
    let uptime_secs = chrono::Utc::now()
        .signed_duration_since(state.started_at)
        .num_seconds()
        .max(0) as u64;
    let aot_cache_hits = state.aot_cache_hits.load(Ordering::Relaxed);
    let max_concurrent = state.config.max_concurrent_jobs.max(1);
    let active_slots = max_concurrent.saturating_sub(state.build_slots.available_permits());
    let cache_dir = state.config.cache_dir.clone();
    let artifacts_dir = state.config.artifacts_dir.clone();
    let (rss_bytes, cache_bytes, artifacts_disk_bytes) = tokio::task::spawn_blocking(move || {
        (
            current_rss_bytes(),
            crate::storage::directory_size(&cache_dir),
            crate::storage::directory_size(&artifacts_dir),
        )
    })
    .await
    .unwrap_or((None, 0, 0));

    let wants_prom = query
        .format
        .as_deref()
        .map(|f| f.eq_ignore_ascii_case("prometheus") || f.eq_ignore_ascii_case("prom"))
        .unwrap_or(false)
        || headers
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .map(|a| a.contains("text/plain"))
            .unwrap_or(false);

    if wants_prom {
        let mut out = String::new();
        out.push_str("# HELP wasmline_ui_uptime_seconds Server process uptime in seconds.\n");
        out.push_str("# TYPE wasmline_ui_uptime_seconds gauge\n");
        out.push_str(&format!("wasmline_ui_uptime_seconds {uptime_secs}\n"));
        out.push_str("# HELP wasmline_ui_jobs_total Build jobs by status.\n");
        out.push_str("# TYPE wasmline_ui_jobs_total gauge\n");
        out.push_str(&format!(
            "wasmline_ui_jobs_total{{status=\"all\"}} {}\n",
            stats.jobs.total
        ));
        out.push_str(&format!(
            "wasmline_ui_jobs_total{{status=\"succeeded\"}} {}\n",
            stats.jobs.succeeded
        ));
        out.push_str(&format!(
            "wasmline_ui_jobs_total{{status=\"failed\"}} {}\n",
            stats.jobs.failed
        ));
        out.push_str(&format!(
            "wasmline_ui_jobs_total{{status=\"active\"}} {}\n",
            stats.jobs.active
        ));
        out.push_str("# HELP wasmline_ui_aot_cache_hits_total Verified AOT build artifact cache hits since startup.\n");
        out.push_str("# TYPE wasmline_ui_aot_cache_hits_total counter\n");
        out.push_str(&format!("wasmline_ui_aot_cache_hits_total {aot_cache_hits}\n"));
        out.push_str("# HELP wasmline_ui_artifacts_count Stored artifacts count.\n");
        out.push_str("# TYPE wasmline_ui_artifacts_count gauge\n");
        out.push_str(&format!("wasmline_ui_artifacts_count {}\n", stats.artifacts.total));
        out.push_str("# HELP wasmline_ui_artifacts_bytes Stored artifacts bytes on disk.\n");
        out.push_str("# TYPE wasmline_ui_artifacts_bytes gauge\n");
        out.push_str(&format!("wasmline_ui_artifacts_bytes {artifacts_disk_bytes}\n"));
        out.push_str("# HELP wasmline_ui_compiler_cache_bytes Compiler cache bytes on disk.\n");
        out.push_str("# TYPE wasmline_ui_compiler_cache_bytes gauge\n");
        out.push_str(&format!("wasmline_ui_compiler_cache_bytes {cache_bytes}\n"));
        out.push_str("# HELP wasmline_ui_packages_count Signed manifest.wlm packages.\n");
        out.push_str("# TYPE wasmline_ui_packages_count gauge\n");
        out.push_str(&format!("wasmline_ui_packages_count {}\n", stats.packages));
        out.push_str("# HELP wasmline_ui_analyses_count Cached Wasm analysis reports.\n");
        out.push_str("# TYPE wasmline_ui_analyses_count gauge\n");
        out.push_str(&format!("wasmline_ui_analyses_count {analysis_count}\n"));
        if let Some(rss) = rss_bytes {
            out.push_str("# HELP wasmline_ui_process_rss_bytes Resident set size in bytes.\n");
            out.push_str("# TYPE wasmline_ui_process_rss_bytes gauge\n");
            out.push_str(&format!("wasmline_ui_process_rss_bytes {rss}\n"));
        }
        let response = Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")
            .body(axum::body::Body::from(out))
            .map_err(ApiError::internal)?;
        return Ok(response);
    }

    Ok(Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "pid": std::process::id(),
        "uptimeSeconds": uptime_secs,
        "rssBytes": rss_bytes,
        "aotCacheHits": aot_cache_hits,
        "activeSlots": active_slots,
        "maxConcurrentJobs": max_concurrent,
        "jobs": {
            "total": stats.jobs.total,
            "succeeded": stats.jobs.succeeded,
            "failed": stats.jobs.failed,
            "active": stats.jobs.active,
        },
        "artifacts": {
            "count": stats.artifacts.total,
            "bytes": stats.artifacts.bytes,
            "bytesOnDisk": artifacts_disk_bytes,
        },
        "packages": stats.packages,
        "analyses": {
            "count": analysis_count,
            "bytes": analysis_bytes,
        },
        "compilerCacheBytes": cache_bytes,
    }))
    .into_response())
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ServiceLogsQuery {
    pub lines: Option<usize>,
}

pub async fn service_logs(
    State(_state): State<AppState>,
    Query(query): Query<ServiceLogsQuery>,
) -> ApiResult<Json<Value>> {
    let limit = query.lines.unwrap_or(150).clamp(10, 1000);
    let result = tokio::task::spawn_blocking(move || read_platform_daemon_logs(limit))
        .await
        .map_err(ApiError::internal)?;
    Ok(Json(result))
}

fn read_platform_daemon_logs(limit: usize) -> Value {
    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("journalctl")
            .args([
                "--user",
                "-u",
                "wasmline-ui.service",
                "-n",
                &limit.to_string(),
                "--no-pager",
                "--output=short-iso",
            ])
            .output();
        match output {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout);
                let lines: Vec<String> = text.lines().map(str::to_string).collect();
                json!({
                    "available": true,
                    "source": "systemd --user (journalctl)",
                    "lines": lines,
                    "note": if lines.is_empty() { Some("No journald entries found for wasmline-ui.service (process may be running in foreground).") } else { None },
                })
            }
            Ok(out) => json!({
                "available": false,
                "source": "systemd --user (journalctl)",
                "lines": [],
                "note": String::from_utf8_lossy(&out.stderr).trim().to_string(),
            }),
            Err(err) => json!({
                "available": false,
                "source": "systemd --user (journalctl)",
                "lines": [],
                "note": format!("journalctl unavailable: {err}"),
            }),
        }
    }
    #[cfg(target_os = "macos")]
    {
        let log_path = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .map(|h| h.join("Library/Logs/wasmline-ui.log"));
        if let Some(path) = log_path {
            if let Ok(content) = std::fs::read_to_string(&path) {
                let all: Vec<String> = content.lines().map(str::to_string).collect();
                let start = all.len().saturating_sub(limit);
                return json!({
                    "available": true,
                    "source": path.display().to_string(),
                    "lines": &all[start..],
                    "note": null,
                });
            }
        }
        json!({
            "available": false,
            "source": "launchd",
            "lines": [],
            "note": "No launchd log file found at ~/Library/Logs/wasmline-ui.log.",
        })
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        json!({
            "available": false,
            "source": "unsupported",
            "lines": [],
            "note": "Daemon log tailing is supported on Linux (systemd --user) and macOS (launchd).",
        })
    }
}
