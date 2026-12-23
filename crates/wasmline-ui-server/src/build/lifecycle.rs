//! Owns submission, semaphore scheduling, immediate cancellation, webhook dispatch, and final status writes.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, bail, Context, Result};
use serde_json::json;
use tokio::sync::Notify;

use super::execute::execute_build;
use super::{BuildRecord, BuildRequest, JobStatus, JobView};
use crate::db::{self, now_rfc3339};
use crate::state::{AppState, LogEvent};
use crate::storage;

pub async fn submit_job(
    state: &AppState,
    input_name: String,
    input_bytes: &[u8],
    request: &BuildRequest,
) -> Result<JobView> {
    if state.stopping.load(Ordering::SeqCst) {
        bail!("server is stopping; new builds are disabled");
    }
    let view = create_job(state, input_name, input_bytes, request).await?;
    if state.stopping.load(Ordering::SeqCst) {
        finish_job(state, &view.id, JobStatus::Cancelled, None, None).await;
        return db::jobs::get(&state.pool, &view.id)
            .await?
            .ok_or_else(|| anyhow!("job was not stored"));
    }
    let input_path = storage::job_input_path(&state.config, &view.id)?;
    let state = state.clone();
    let job_id = view.id.clone();
    let request = request.clone();
    tokio::spawn(async move {
        run_job(state, job_id, input_path, request).await;
    });
    Ok(view)
}

async fn create_job(
    state: &AppState,
    input_name: String,
    input_bytes: &[u8],
    request: &BuildRequest,
) -> Result<JobView> {
    let id = uuid::Uuid::new_v4().to_string();
    let input_path = storage::job_input_path(&state.config, &id)?;
    let parent = input_path
        .parent()
        .ok_or_else(|| anyhow!("invalid job input path"))?;
    std::fs::create_dir_all(parent)?;
    std::fs::write(&input_path, input_bytes)?;
    let input_sha256 = storage::sha256_bytes(input_bytes);
    db::jobs::insert(
        &state.pool,
        &id,
        &input_name,
        &input_sha256,
        input_bytes.len() as i64,
        &serde_json::to_string(request)?,
    )
    .await?;
    let initial_cancel = state.stopping.load(Ordering::SeqCst);
    state
        .cancels
        .lock()
        .await
        .insert(id.clone(), Arc::new(AtomicBool::new(initial_cancel)));
    state
        .cancel_notifies
        .lock()
        .await
        .insert(id.clone(), Arc::new(Notify::new()));
    db::jobs::get(&state.pool, &id)
        .await?
        .ok_or_else(|| anyhow!("job was not stored"))
}

pub async fn retry_job(state: &AppState, old_id: &str) -> Result<JobView> {
    let old = db::jobs::get(&state.pool, old_id)
        .await?
        .ok_or_else(|| anyhow!("job not found"))?;
    let input_path = storage::job_input_path(&state.config, old_id)?;
    let bytes = std::fs::read(&input_path)
        .with_context(|| format!("input file missing for job {old_id}"))?;
    // Preserve the previous fallback for legacy/unreadable request JSON.
    let request: BuildRequest = serde_json::from_value(old.request).unwrap_or_default();
    submit_job(state, old.input_name, &bytes, &request).await
}

pub(super) async fn append_log(state: &AppState, job_id: &str, line: &str) {
    let trimmed = line.trim_end();
    let now = now_rfc3339();
    let seq = match db::jobs::append_log(&state.pool, job_id, trimmed, &now).await {
        Ok(seq) => seq,
        Err(error) => {
            tracing::error!(%job_id, %error, "persisting build log failed");
            0
        }
    };
    // Persist first, then broadcast the exact line + seq for Last-Event-ID deduplication.
    let _ = state.logs_tx.send(LogEvent {
        job_id: job_id.to_string(),
        seq,
        line: trimmed.to_string(),
        timestamp: now,
        done: None,
    });
}

async fn finish_job(
    state: &AppState,
    job_id: &str,
    status: JobStatus,
    record: Option<&BuildRecord>,
    error: Option<&str>,
) {
    let cancelled = state
        .cancels
        .lock()
        .await
        .remove(job_id)
        .map(|flag| flag.load(Ordering::SeqCst))
        .unwrap_or_else(|| state.stopping.load(Ordering::SeqCst));
    state.cancel_notifies.lock().await.remove(job_id);
    let (status, record, error) = if cancelled {
        (JobStatus::Cancelled, None, None)
    } else {
        (status, record, error)
    };
    if let Err(error) = db::jobs::finish(&state.pool, job_id, status, record, error).await {
        tracing::error!(%job_id, %error, "persisting final build status failed");
    }
    let _ = state.logs_tx.send(LogEvent {
        job_id: job_id.to_string(),
        seq: 0,
        line: String::new(),
        timestamp: now_rfc3339(),
        done: Some(status.as_str().to_string()),
    });
    let event = match status {
        JobStatus::Succeeded => Some("build.succeeded"),
        JobStatus::Failed => Some("build.failed"),
        JobStatus::Cancelled => Some("build.cancelled"),
        _ => None,
    };
    if let Some(event) = event {
        crate::webhooks::dispatch_event(
            state,
            event,
            json!({
                "jobId": job_id,
                "status": status.as_str(),
                "error": error,
                "outputCount": record.map(|r| r.compiled_outputs.len()).unwrap_or(0),
            }),
        );
    }
}

pub async fn cancel_job(state: &AppState, job_id: &str) -> Result<()> {
    let requested = {
        let cancels = state.cancels.lock().await;
        if let Some(cancel) = cancels.get(job_id) {
            cancel.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    };
    if let Some(notify) = state.cancel_notifies.lock().await.get(job_id).cloned() {
        notify.notify_waiters();
    }
    if requested {
        append_log(state, job_id, "[cancel] cancellation requested").await;
        // Queued cancellation is visible immediately and cannot be overwritten
        // when the waiting task eventually obtains a semaphore permit.
        db::jobs::cancel_queued(&state.pool, job_id).await?;
    }
    // Keep the existing idempotent response for absent/already-finished IDs.
    Ok(())
}

pub async fn request_shutdown(state: &AppState) {
    state.stopping.store(true, Ordering::SeqCst);
    let _ = state.shutdown_tx.send(true);
    let active = {
        let cancels = state.cancels.lock().await;
        cancels
            .iter()
            .map(|(id, flag)| {
                flag.store(true, Ordering::SeqCst);
                id.clone()
            })
            .collect::<Vec<_>>()
    };
    let notifies: Vec<Arc<Notify>> = state
        .cancel_notifies
        .lock()
        .await
        .values()
        .cloned()
        .collect();
    for notify in notifies {
        notify.notify_waiters();
    }
    for id in active {
        append_log(state, &id, "[cancel] server stopping").await;
        // Only live, process-owned jobs are affected by request_shutdown.
        if let Err(error) =
            db::jobs::finish(&state.pool, &id, JobStatus::Cancelled, None, None).await
        {
            tracing::error!(job_id = %id, %error, "persisting shutdown cancellation failed");
        }
        let _ = state.logs_tx.send(LogEvent {
            job_id: id,
            seq: 0,
            line: String::new(),
            timestamp: now_rfc3339(),
            done: Some(JobStatus::Cancelled.as_str().to_string()),
        });
    }
}

fn completion_status(cancelled: bool, succeeded: bool) -> JobStatus {
    if cancelled {
        JobStatus::Cancelled
    } else if succeeded {
        JobStatus::Succeeded
    } else {
        JobStatus::Failed
    }
}

async fn run_job(state: AppState, job_id: String, input_path: PathBuf, request: BuildRequest) {
    let cancel = state
        .cancels
        .lock()
        .await
        .entry(job_id.clone())
        .or_insert_with(|| Arc::new(AtomicBool::new(state.stopping.load(Ordering::SeqCst))))
        .clone();
    let cancel_notify = state
        .cancel_notifies
        .lock()
        .await
        .entry(job_id.clone())
        .or_insert_with(|| Arc::new(Notify::new()))
        .clone();
    if cancel.load(Ordering::SeqCst) {
        finish_job(&state, &job_id, JobStatus::Cancelled, None, None).await;
        return;
    }
    let permit = match state.build_slots.clone().acquire_owned().await {
        Ok(permit) => permit,
        Err(_) => {
            finish_job(&state, &job_id, JobStatus::Cancelled, None, None).await;
            return;
        }
    };
    if cancel.load(Ordering::SeqCst) {
        finish_job(&state, &job_id, JobStatus::Cancelled, None, None).await;
        return;
    }
    if let Err(error) = db::jobs::set_running(&state.pool, &job_id).await {
        let message = format!("storing running build status failed: {error}");
        append_log(&state, &job_id, &format!("[error] {message}")).await;
        finish_job(&state, &job_id, JobStatus::Failed, None, Some(&message)).await;
        return;
    }
    append_log(&state, &job_id, "[start] preparing build").await;
    let result = execute_build(
        &state,
        &job_id,
        &input_path,
        &request,
        &cancel,
        &cancel_notify,
    )
    .await;
    let status = completion_status(cancel.load(Ordering::SeqCst), result.is_ok());
    match (status, result) {
        (JobStatus::Succeeded, Ok(record)) => {
            append_log(&state, &job_id, "[done] build completed").await;
            finish_job(&state, &job_id, status, Some(&record), None).await;
        }
        (JobStatus::Cancelled, _) => {
            append_log(&state, &job_id, "[cancel] build cancelled").await;
            finish_job(&state, &job_id, status, None, None).await;
        }
        (_, Err(error)) => {
            let message = format!("{error:#}");
            append_log(&state, &job_id, &format!("[error] {message}")).await;
            finish_job(&state, &job_id, JobStatus::Failed, None, Some(&message)).await;
        }
        _ => unreachable!("successful build has a success or cancellation status"),
    }
    drop(permit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_wins_over_success_and_existing_status_strings_remain() {
        assert_eq!(completion_status(true, true).as_str(), "cancelled");
        assert_eq!(completion_status(true, false).as_str(), "cancelled");
        assert_eq!(completion_status(false, true).as_str(), "succeeded");
        assert_eq!(completion_status(false, false).as_str(), "failed");
        assert_eq!(JobStatus::Queued.as_str(), "queued");
        assert_eq!(JobStatus::Running.as_str(), "running");
    }

    #[tokio::test]
    async fn queued_cancel_persists_and_completed_flag_is_released() {
        let state = crate::state::test_state().await;
        db::jobs::insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}")
            .await
            .unwrap();
        let flag = Arc::new(AtomicBool::new(false));
        state.cancels.lock().await.insert("job".into(), flag.clone());
        cancel_job(&state, "job").await.unwrap();
        assert!(flag.load(Ordering::SeqCst));
        assert_eq!(
            db::jobs::get(&state.pool, "job").await.unwrap().unwrap().status,
            "cancelled"
        );
        finish_job(&state, "job", JobStatus::Succeeded, None, None).await;
        assert_eq!(
            db::jobs::get(&state.pool, "job").await.unwrap().unwrap().status,
            "cancelled"
        );
        assert!(state.cancels.lock().await.is_empty());
        let before = db::jobs::get(&state.pool, "job").await.unwrap().unwrap().logs;
        cancel_job(&state, "job").await.unwrap();
        assert_eq!(
            db::jobs::get(&state.pool, "job").await.unwrap().unwrap().logs,
            before
        );
    }

    #[tokio::test]
    async fn shutdown_cancels_live_jobs_without_rewriting_unowned_history() {
        let state = crate::state::test_state().await;
        for id in ["live", "historical"] {
            db::jobs::insert(&state.pool, id, "in.wasm", &"a".repeat(64), 8, "{}")
                .await
                .unwrap();
        }
        let flag = Arc::new(AtomicBool::new(false));
        state.cancels.lock().await.insert("live".into(), flag.clone());
        request_shutdown(&state).await;
        assert!(state.stopping.load(Ordering::SeqCst));
        assert!(flag.load(Ordering::SeqCst));
        assert_eq!(
            db::jobs::get(&state.pool, "live").await.unwrap().unwrap().status,
            "cancelled"
        );
        assert_eq!(
            db::jobs::get(&state.pool, "historical")
                .await
                .unwrap()
                .unwrap()
                .status,
            "queued"
        );
    }
}
