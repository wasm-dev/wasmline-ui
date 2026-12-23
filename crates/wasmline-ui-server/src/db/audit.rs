use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Row, SqlitePool};

use super::now_rfc3339;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub id: i64,
    pub timestamp: String,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub status: String,
    pub detail: Option<Value>,
}

pub async fn record(
    pool: &SqlitePool,
    action: &str,
    resource_type: &str,
    resource_id: Option<&str>,
    status: &str,
    detail: Option<Value>,
) {
    let detail_json = detail.and_then(|v| serde_json::to_string(&v).ok());
    let _ = sqlx::query(
        "INSERT INTO audit_logs (timestamp, action, resource_type, resource_id, status, detail_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(now_rfc3339())
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(status)
    .bind(detail_json)
    .execute(pool)
    .await;
}

pub async fn list(
    pool: &SqlitePool,
    action: Option<&str>,
    resource_type: Option<&str>,
    limit: i64,
) -> Result<Vec<AuditEntry>, sqlx::Error> {
    let limit = limit.clamp(1, 500);
    let rows = sqlx::query(
        "SELECT id, timestamp, action, resource_type, resource_id, status, detail_json
         FROM audit_logs
         WHERE (?1 IS NULL OR action = ?1)
           AND (?2 IS NULL OR resource_type = ?2)
         ORDER BY id DESC LIMIT ?3",
    )
    .bind(action)
    .bind(resource_type)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            let detail_json: Option<String> = row.get("detail_json");
            AuditEntry {
                id: row.get("id"),
                timestamp: row.get("timestamp"),
                action: row.get("action"),
                resource_type: row.get("resource_type"),
                resource_id: row.get("resource_id"),
                status: row.get("status"),
                detail: detail_json.and_then(|s| serde_json::from_str(&s).ok()),
            }
        })
        .collect())
}
