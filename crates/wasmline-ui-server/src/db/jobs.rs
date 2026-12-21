//! SQLite job records and transitions. In-memory task/cancel ownership is in build::lifecycle.

use anyhow::Result;
use sqlx::{Row, SqlitePool};

use crate::build::{BuildRecord, JobStatus, JobView};
use super::now_rfc3339;

fn job_from_row(row: &sqlx::sqlite::SqliteRow) -> JobView {
    let request_json: String = row.get("request_json");
    let record_json: Option<String> = row.get("record_json");
    JobView {
        id: row.get("id"), status: row.get("status"), created_at: row.get("created_at"), updated_at: row.get("updated_at"),
        input_name: row.get("input_name"), input_sha256: row.get("input_sha256"), input_size: row.get("input_size"),
        request: serde_json::from_str(&request_json).unwrap_or(serde_json::Value::Null),
        error: row.get("error"), logs: row.get("logs"),
        record: record_json.and_then(|value| serde_json::from_str(&value).ok()),
    }
}

pub async fn list(pool: &SqlitePool, limit: i64) -> Result<Vec<JobView>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, NULL AS logs FROM jobs ORDER BY created_at DESC LIMIT ?1",
    ).bind(limit).fetch_all(pool).await?;
    Ok(rows.iter().map(job_from_row).collect())
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Option<JobView>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, logs FROM jobs WHERE id = ?1",
    ).bind(id).fetch_optional(pool).await?;
    Ok(row.as_ref().map(job_from_row))
}

pub async fn insert(pool: &SqlitePool, id: &str, input_name: &str, input_sha256: &str, input_size: i64, request_json: &str) -> Result<(), sqlx::Error> {
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO jobs (id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, logs) VALUES (?1, ?2, ?3, ?3, ?4, ?5, ?6, ?7, '')",
    ).bind(id).bind(JobStatus::Queued.as_str()).bind(&now).bind(input_name).bind(input_sha256)
        .bind(input_size).bind(request_json).execute(pool).await?;
    Ok(())
}

pub async fn append_log(pool: &SqlitePool, job_id: &str, line: &str, timestamp: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE jobs SET logs = logs || ?1, updated_at = ?2 WHERE id = ?3")
        .bind(format!("{line}\n")).bind(timestamp).bind(job_id).execute(pool).await?;
    Ok(())
}

pub async fn set_running(pool: &SqlitePool, job_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = 'queued'")
        .bind(JobStatus::Running.as_str()).bind(now_rfc3339()).bind(job_id).execute(pool).await?;
    Ok(())
}

pub async fn cancel_queued(pool: &SqlitePool, job_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = 'queued'")
        .bind(JobStatus::Cancelled.as_str()).bind(now_rfc3339()).bind(job_id).execute(pool).await?;
    Ok(())
}

pub async fn finish(pool: &SqlitePool, job_id: &str, status: JobStatus, record: Option<&BuildRecord>, error: Option<&str>) -> Result<()> {
    let record_json = record.map(serde_json::to_string).transpose()?;
    // A shutdown cancellation is terminal even if a blocking compiler returns later.
    // Existing logs, records and artifacts are never deleted by a transition.
    sqlx::query(
        "UPDATE jobs SET status = ?1, updated_at = ?2, record_json = COALESCE(?3, record_json), error = ?4 WHERE id = ?5 AND status IN ('queued','running')",
    ).bind(status.as_str()).bind(now_rfc3339()).bind(record_json).bind(error).bind(job_id).execute(pool).await?;
    Ok(())
}

pub async fn active_ids(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query("SELECT id FROM jobs WHERE status IN ('queued','running')")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|row| row.get("id")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn terminal_status_and_log_history_survive_late_worker_writes() {
        let state = crate::state::test_state().await;
        insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}").await.unwrap();
        append_log(&state.pool, "job", "first", "time").await.unwrap();
        cancel_queued(&state.pool, "job").await.unwrap();
        set_running(&state.pool, "job").await.unwrap();
        finish(&state.pool, "job", JobStatus::Succeeded, None, None).await.unwrap();
        let job = get(&state.pool, "job").await.unwrap().unwrap();
        assert_eq!(job.status, "cancelled");
        assert_eq!(job.logs.as_deref(), Some("first\n"));
        assert!(list(&state.pool, 200).await.unwrap()[0].logs.is_none());
    }

    #[tokio::test]
    async fn stored_provenance_is_returned_without_rewriting_record_json() {
        let state = crate::state::test_state().await;
        insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}").await.unwrap();
        let ordinary = concat!("compiler", "Executable", "Sha256");
        let stored = format!("{{\"schemaVersion\":1,\"compilerProvenance\":[{{\"{ordinary}\":\"digest\"}}],\"unrelated\":\"preserve\"}}");
        sqlx::query("UPDATE jobs SET record_json = ?1 WHERE id = ?2").bind(&stored).bind("job").execute(&state.pool).await.unwrap();
        let record = get(&state.pool, "job").await.unwrap().unwrap().record.unwrap();
        assert_eq!(record, serde_json::from_str::<serde_json::Value>(&stored).unwrap());
        assert_eq!(record["compilerProvenance"][0][ordinary], "digest");
        assert_eq!(record["compilerProvenance"][0]["compilerExecutableSha256"], "digest");
        assert_eq!(record["unrelated"], "preserve");
        let still_stored: String = sqlx::query_scalar("SELECT record_json FROM jobs WHERE id = ?1").bind("job").fetch_one(&state.pool).await.unwrap();
        assert_eq!(still_stored, stored);
    }
}
