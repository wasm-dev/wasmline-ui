//! Artifact metadata is shared by HTTP views, input-Wasm analysis and build publication.

use std::collections::HashSet;

use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};
use wasmline_ui_core::wasm::ArtifactSizeEntry;

use super::now_rfc3339;
use crate::build::CompiledOutputRecord;

pub struct Artifact {
    pub sha256: String,
    pub size_bytes: i64,
    pub format: String,
    pub backend: Option<String>,
    pub profile_id: Option<String>,
    pub requested_target: Option<String>,
    pub normalized_target: Option<String>,
    pub source_job: Option<String>,
    pub source_input_sha256: Option<String>,
    pub relative_path: String,
    pub created_at: String,
}

impl Artifact {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Self {
        Self {
            sha256: row.get("sha256"),
            size_bytes: row.get("size_bytes"),
            format: row.get("format"),
            backend: row.get("backend"),
            profile_id: row.get("profile_id"),
            requested_target: row.get("requested_target"),
            normalized_target: row.get("normalized_target"),
            source_job: row.get("source_job"),
            source_input_sha256: row.get("source_input_sha256"),
            relative_path: row.get("relative_path"),
            created_at: row.get("created_at"),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "sha256": self.sha256,
            "sizeBytes": self.size_bytes,
            "format": self.format,
            "backend": self.backend,
            "profileId": self.profile_id,
            "requestedTarget": self.requested_target,
            "normalizedTarget": self.normalized_target,
            "sourceJob": self.source_job,
            "sourceInputSha256": self.source_input_sha256,
            "relativePath": self.relative_path,
            "createdAt": self.created_at,
            "downloadUrl": format!("/api/artifacts/{}/download", self.sha256),
        })
    }
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Artifact>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at FROM artifacts ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(Artifact::from_row).collect())
}

pub async fn get(pool: &SqlitePool, sha256: &str) -> Result<Option<Artifact>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at FROM artifacts WHERE sha256 = ?1",
    )
    .bind(sha256)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(Artifact::from_row))
}

pub async fn find_cached_aot(
    pool: &SqlitePool,
    source_input_sha256: &str,
    normalized_target: &str,
    profile_id: &str,
) -> Result<Option<Artifact>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at
         FROM artifacts
         WHERE source_input_sha256 = ?1 AND normalized_target = ?2 AND profile_id = ?3
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(source_input_sha256)
    .bind(normalized_target)
    .bind(profile_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(Artifact::from_row))
}

pub async fn delete(pool: &SqlitePool, sha256: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM artifacts WHERE sha256 = ?1")
        .bind(sha256)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn store(
    pool: &SqlitePool,
    job_id: &str,
    input_sha256: &str,
    output: &CompiledOutputRecord,
) -> Result<(), sqlx::Error> {
    let now = now_rfc3339();
    // Keep the original upsert policy: content is shared and source_job is the
    // first publisher, not a per-build ownership relationship.
    sqlx::query(
        "INSERT INTO artifacts (sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(sha256) DO UPDATE SET
           size_bytes = excluded.size_bytes,
           format = excluded.format,
           backend = excluded.backend,
           profile_id = COALESCE(excluded.profile_id, artifacts.profile_id),
           requested_target = COALESCE(excluded.requested_target, artifacts.requested_target),
           normalized_target = COALESCE(excluded.normalized_target, artifacts.normalized_target),
           source_input_sha256 = COALESCE(excluded.source_input_sha256, artifacts.source_input_sha256),
           relative_path = excluded.relative_path",
    )
    .bind(&output.sha256)
    .bind(output.size_bytes as i64)
    .bind(output.format.as_str())
    .bind(output.artifact_backend.map(|backend| backend.as_str()))
    .bind(&output.aot_compatibility_profile_id)
    .bind(&output.requested_target)
    .bind(&output.normalized_target)
    .bind(job_id)
    .bind(input_sha256)
    .bind(&output.content_relative_path)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn for_input(
    pool: &SqlitePool,
    input_sha256: &str,
    input_size: u64,
) -> Result<Vec<ArtifactSizeEntry>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, format, backend, profile_id, normalized_target FROM artifacts WHERE source_input_sha256 = ?1 ORDER BY size_bytes DESC",
    )
    .bind(input_sha256)
    .fetch_all(pool)
    .await?;
    Ok(rows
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
        .collect())
}

pub async fn find_referencing_jobs(
    pool: &SqlitePool,
    sha256: &str,
) -> Result<Vec<Value>, sqlx::Error> {
    let pattern = format!("%{sha256}%");
    let rows = sqlx::query(
        "SELECT id, input_name, status, created_at FROM jobs
         WHERE record_json LIKE ?1 OR input_sha256 = ?2
         ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&pattern)
    .bind(sha256)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            json!({
                "id": row.get::<String, _>("id"),
                "inputName": row.get::<String, _>("input_name"),
                "status": row.get::<String, _>("status"),
                "createdAt": row.get::<String, _>("created_at"),
            })
        })
        .collect())
}

pub async fn find_referencing_packages(
    pool: &SqlitePool,
    sha256: &str,
) -> Result<Vec<Value>, sqlx::Error> {
    let pattern = format!("%{sha256}%");
    let rows = sqlx::query(
        "SELECT sha256, plugin_id, version, created_at FROM packages
         WHERE report_json LIKE ?1
         ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            json!({
                "sha256": row.get::<String, _>("sha256"),
                "pluginId": row.get::<Option<String>, _>("plugin_id"),
                "version": row.get::<Option<String>, _>("version"),
                "createdAt": row.get::<String, _>("created_at"),
            })
        })
        .collect())
}

/// Returns artifacts that are not referenced by any remaining build record or signed manifest package.
pub async fn list_orphans(pool: &SqlitePool) -> Result<Vec<Artifact>, sqlx::Error> {
    let all = list(pool).await?;
    if all.is_empty() {
        return Ok(Vec::new());
    }
    let mut referenced = HashSet::<String>::new();
    let job_rows = sqlx::query("SELECT input_sha256, record_json FROM jobs")
        .fetch_all(pool)
        .await?;
    for row in job_rows {
        let input_sha: String = row.get("input_sha256");
        referenced.insert(input_sha);
        let record_json: Option<String> = row.get("record_json");
        if let Some(raw) = record_json {
            if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                if let Some(outputs) = val.get("compiledOutputs").and_then(Value::as_array) {
                    for out in outputs {
                        if let Some(sha) = out.get("sha256").and_then(Value::as_str) {
                            referenced.insert(sha.to_string());
                        }
                    }
                }
            }
        }
    }
    let pkg_rows = sqlx::query("SELECT report_json FROM packages")
        .fetch_all(pool)
        .await?;
    for row in pkg_rows {
        let report_json: String = row.get("report_json");
        if let Ok(val) = serde_json::from_str::<Value>(&report_json) {
            if let Some(arts) = val
                .get("sizeComposition")
                .and_then(|sc| sc.get("artifacts"))
                .and_then(Value::as_array)
            {
                for art in arts {
                    if let Some(sha) = art.get("sha256").and_then(Value::as_str) {
                        referenced.insert(sha.to_string());
                    }
                }
            }
        }
    }
    Ok(all
        .into_iter()
        .filter(|artifact| !referenced.contains(&artifact.sha256))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::CompiledOutputRecord;
    use wasmline_ui_proto::ArtifactFormat;

    #[tokio::test]
    async fn shared_digest_keeps_first_source_job_and_existing_upsert_policy() {
        let state = crate::state::test_state().await;
        let output = CompiledOutputRecord {
            requested_target: "wasm32".into(),
            normalized_target: "wasm32".into(),
            format: ArtifactFormat::RawWasm,
            artifact_backend: None,
            aot_compatibility_profile_id: None,
            operating_system: None,
            architecture: "wasm32".into(),
            pointer_width: 32,
            cpu_feature_profile: None,
            sha256: "a".repeat(64),
            size_bytes: 8,
            content_relative_path: "artifacts/content.wasm".into(),
        };
        for id in ["first", "second"] {
            super::super::jobs::insert(&state.pool, id, "in.wasm", &"b".repeat(64), 8, "{}")
                .await
                .unwrap();
        }
        store(&state.pool, "first", "input-first", &output)
            .await
            .unwrap();
        store(&state.pool, "second", "input-second", &output)
            .await
            .unwrap();
        let artifact = get(&state.pool, &output.sha256).await.unwrap().unwrap();
        assert_eq!(artifact.source_job.as_deref(), Some("first"));
        assert_eq!(artifact.source_input_sha256.as_deref(), Some("input-second"));
        assert_eq!(list(&state.pool).await.unwrap().len(), 1);
        assert_eq!(
            for_input(&state.pool, "input-second", 0).await.unwrap()[0].ratio_to_input,
            None
        );
        delete(&state.pool, &output.sha256).await.unwrap();
        assert!(super::super::jobs::get(&state.pool, "first")
            .await
            .unwrap()
            .is_some());
        assert!(super::super::jobs::get(&state.pool, "second")
            .await
            .unwrap()
            .is_some());
    }
}
