//! SQLite job records and transitions. In-memory task/cancel ownership is in build::lifecycle.

use anyhow::Result;
use sqlx::{Row, SqlitePool};

use super::now_rfc3339;
use crate::build::{BuildRecord, JobStatus, JobView};

fn job_from_row(row: &sqlx::sqlite::SqliteRow) -> JobView {
    let request_json: String = row.get("request_json");
    let record_json: Option<String> = row.get("record_json");
    JobView {
        id: row.get("id"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        input_name: row.get("input_name"),
        input_sha256: row.get("input_sha256"),
        input_size: row.get("input_size"),
        request: serde_json::from_str(&request_json).unwrap_or(serde_json::Value::Null),
        error: row.get("error"),
        logs: row.get("logs"),
        record: record_json.and_then(|value| serde_json::from_str(&value).ok()),
    }
}

#[cfg(test)]
pub async fn list(pool: &SqlitePool, limit: i64) -> Result<Vec<JobView>, sqlx::Error> {
    list_filtered(pool, None, None, limit, 0).await
}

pub async fn list_filtered(
    pool: &SqlitePool,
    status: Option<&str>,
    query: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<JobView>, sqlx::Error> {
    let limit = limit.clamp(1, 500);
    let offset = offset.max(0);
    let like = query
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));
    let status = status.map(str::trim).filter(|s| !s.is_empty());
    let rows = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, NULL AS logs
         FROM jobs
         WHERE (?1 IS NULL OR status = ?1)
           AND (?2 IS NULL OR LOWER(id) LIKE ?2 OR LOWER(input_name) LIKE ?2 OR LOWER(input_sha256) LIKE ?2)
         ORDER BY created_at DESC LIMIT ?3 OFFSET ?4",
    )
    .bind(status)
    .bind(like)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(job_from_row).collect())
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Option<JobView>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, logs FROM jobs WHERE id = ?1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut job = job_from_row(&row);
    let log_rows = sqlx::query("SELECT line FROM job_logs WHERE job_id = ?1 ORDER BY seq ASC")
        .bind(id)
        .fetch_all(pool)
        .await?;
    if !log_rows.is_empty() {
        let mut combined = String::new();
        if let Some(legacy) = job.logs.as_deref() {
            if !legacy.is_empty() {
                combined.push_str(legacy);
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
            }
        }
        for log_row in log_rows {
            let line: String = log_row.get("line");
            combined.push_str(&line);
            combined.push('\n');
        }
        job.logs = Some(combined);
    }
    Ok(Some(job))
}

pub async fn list_logs_after(
    pool: &SqlitePool,
    job_id: &str,
    after_seq: i64,
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT seq, line FROM job_logs WHERE job_id = ?1 AND seq > ?2 ORDER BY seq ASC",
    )
    .bind(job_id)
    .bind(after_seq)
    .fetch_all(pool)
    .await?;
    if !rows.is_empty() {
        return Ok(rows
            .into_iter()
            .map(|r| (r.get::<i64, _>("seq"), r.get::<String, _>("line")))
            .collect());
    }
    // Fall back to legacy inline jobs.logs column for rows created prior to job_logs migration.
    let legacy: Option<String> = sqlx::query_scalar("SELECT logs FROM jobs WHERE id = ?1")
        .bind(job_id)
        .fetch_optional(pool)
        .await?;
    let Some(legacy) = legacy else {
        return Ok(Vec::new());
    };
    Ok(legacy
        .lines()
        .enumerate()
        .map(|(i, line)| ((i + 1) as i64, line.to_string()))
        .filter(|(seq, _)| *seq > after_seq)
        .collect())
}

pub async fn insert(
    pool: &SqlitePool,
    id: &str,
    input_name: &str,
    input_sha256: &str,
    input_size: i64,
    request_json: &str,
) -> Result<(), sqlx::Error> {
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO jobs (id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, logs) VALUES (?1, ?2, ?3, ?3, ?4, ?5, ?6, ?7, '')",
    )
    .bind(id)
    .bind(JobStatus::Queued.as_str())
    .bind(&now)
    .bind(input_name)
    .bind(input_sha256)
    .bind(input_size)
    .bind(request_json)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn append_log(
    pool: &SqlitePool,
    job_id: &str,
    line: &str,
    timestamp: &str,
) -> Result<i64, sqlx::Error> {
    let next_seq: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) + 1 FROM job_logs WHERE job_id = ?1")
            .bind(job_id)
            .fetch_one(pool)
            .await?;
    sqlx::query(
        "INSERT INTO job_logs (job_id, seq, timestamp, line) VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(job_id)
    .bind(next_seq)
    .bind(timestamp)
    .bind(line)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE jobs SET updated_at = ?1 WHERE id = ?2")
        .bind(timestamp)
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(next_seq)
}

pub async fn set_running(pool: &SqlitePool, job_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = 'queued'")
        .bind(JobStatus::Running.as_str())
        .bind(now_rfc3339())
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn cancel_queued(pool: &SqlitePool, job_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2 WHERE id = ?3 AND status = 'queued'")
        .bind(JobStatus::Cancelled.as_str())
        .bind(now_rfc3339())
        .bind(job_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn finish(
    pool: &SqlitePool,
    job_id: &str,
    status: JobStatus,
    record: Option<&BuildRecord>,
    error: Option<&str>,
) -> Result<()> {
    let record_json = record.map(serde_json::to_string).transpose()?;
    // A shutdown cancellation is terminal even if a blocking compiler returns later.
    // Existing logs, records and artifacts are never deleted by a transition.
    sqlx::query(
        "UPDATE jobs SET status = ?1, updated_at = ?2, record_json = COALESCE(?3, record_json), error = ?4 WHERE id = ?5 AND status IN ('queued','running')",
    )
    .bind(status.as_str())
    .bind(now_rfc3339())
    .bind(record_json)
    .bind(error)
    .bind(job_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn active_ids(pool: &SqlitePool) -> Result<Vec<String>, sqlx::Error> {
    let rows = sqlx::query("SELECT id FROM jobs WHERE status IN ('queued','running')")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|row| row.get("id")).collect())
}

/// Marks orphaned `queued` or `running` jobs left behind by an unclean crash/SIGKILL as `failed`
/// so active job counters and maintenance cleanup are never permanently wedged.
pub async fn recover_interrupted_jobs(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let res = sqlx::query(
        "UPDATE jobs SET status = 'failed', updated_at = ?1, error = COALESCE(error, 'interrupted by server restart')
         WHERE status IN ('queued','running')",
    )
    .bind(now_rfc3339())
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM job_logs WHERE job_id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    let res = sqlx::query("DELETE FROM jobs WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn terminal_status_and_log_history_survive_late_worker_writes() {
        let state = crate::state::test_state().await;
        insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}")
            .await
            .unwrap();
        let seq = append_log(&state.pool, "job", "first", "time")
            .await
            .unwrap();
        assert_eq!(seq, 1);
        cancel_queued(&state.pool, "job").await.unwrap();
        set_running(&state.pool, "job").await.unwrap();
        finish(&state.pool, "job", JobStatus::Succeeded, None, None)
            .await
            .unwrap();
        let job = get(&state.pool, "job").await.unwrap().unwrap();
        assert_eq!(job.status, "cancelled");
        assert_eq!(job.logs.as_deref(), Some("first\n"));
        assert!(list(&state.pool, 200).await.unwrap()[0].logs.is_none());
    }

    #[tokio::test]
    async fn stored_provenance_is_returned_without_rewriting_record_json() {
        let state = crate::state::test_state().await;
        insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}")
            .await
            .unwrap();
        let ordinary = concat!("compiler", "Executable", "Sha256");
        let stored = format!(
            "{{\"schemaVersion\":1,\"compilerProvenance\":[{{\"{ordinary}\":\"digest\"}}],\"unrelated\":\"preserve\"}}"
        );
        sqlx::query("UPDATE jobs SET record_json = ?1 WHERE id = ?2")
            .bind(&stored)
            .bind("job")
            .execute(&state.pool)
            .await
            .unwrap();
        let record = get(&state.pool, "job").await.unwrap().unwrap().record.unwrap();
        assert_eq!(
            record,
            serde_json::from_str::<serde_json::Value>(&stored).unwrap()
        );
        assert_eq!(record["compilerProvenance"][0][ordinary], "digest");
        assert_eq!(
            record["compilerProvenance"][0]["compilerExecutableSha256"],
            "digest"
        );
        assert_eq!(record["unrelated"], "preserve");
        let still_stored: String =
            sqlx::query_scalar("SELECT record_json FROM jobs WHERE id = ?1")
                .bind("job")
                .fetch_one(&state.pool)
                .await
                .unwrap();
        assert_eq!(still_stored, stored);
    }
}
