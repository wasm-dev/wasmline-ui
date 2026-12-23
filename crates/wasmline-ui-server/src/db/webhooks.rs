use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};

use super::now_rfc3339;

#[derive(Debug, Clone)]
pub struct WebhookRecord {
    pub id: String,
    pub name: String,
    pub url: String,
    pub secret: Option<String>,
    pub events: Vec<String>,
    pub enabled: bool,
    pub created_at: String,
}

impl WebhookRecord {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Self {
        let events_json: String = row.get("events_json");
        let enabled: i64 = row.get("enabled");
        Self {
            id: row.get("id"),
            name: row.get("name"),
            url: row.get("url"),
            secret: row.get("secret"),
            events: serde_json::from_str(&events_json).unwrap_or_default(),
            enabled: enabled != 0,
            created_at: row.get("created_at"),
        }
    }

    pub fn to_public_json(&self) -> Value {
        json!({
            "id": self.id,
            "name": self.name,
            "url": self.url,
            "hasSecret": self.secret.as_deref().map(|s| !s.is_empty()).unwrap_or(false),
            "events": self.events,
            "enabled": self.enabled,
            "createdAt": self.created_at,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookDelivery {
    pub id: i64,
    pub webhook_id: String,
    pub event: String,
    pub status_code: Option<i64>,
    pub ok: bool,
    pub error: Option<String>,
    pub duration_ms: i64,
    pub created_at: String,
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<WebhookRecord>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, url, secret, events_json, enabled, created_at FROM webhooks ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(WebhookRecord::from_row).collect())
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Option<WebhookRecord>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, name, url, secret, events_json, enabled, created_at FROM webhooks WHERE id = ?1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(WebhookRecord::from_row))
}

pub async fn list_enabled_for_event(
    pool: &SqlitePool,
    event: &str,
) -> Result<Vec<WebhookRecord>, sqlx::Error> {
    let all = list(pool).await?;
    Ok(all
        .into_iter()
        .filter(|hook| {
            hook.enabled
                && (hook.events.is_empty()
                    || hook.events.iter().any(|e| e == "*" || e == event))
        })
        .collect())
}

pub async fn upsert(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    url: &str,
    secret: Option<&str>,
    events: &[String],
    enabled: bool,
) -> Result<WebhookRecord, sqlx::Error> {
    let now = now_rfc3339();
    let events_json = serde_json::to_string(events).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "INSERT INTO webhooks (id, name, url, secret, events_json, enabled, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
           name = excluded.name,
           url = excluded.url,
           secret = COALESCE(excluded.secret, webhooks.secret),
           events_json = excluded.events_json,
           enabled = excluded.enabled",
    )
    .bind(id)
    .bind(name)
    .bind(url)
    .bind(secret)
    .bind(&events_json)
    .bind(if enabled { 1i64 } else { 0i64 })
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(get(pool, id).await?.unwrap())
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM webhook_deliveries WHERE webhook_id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    let res = sqlx::query("DELETE FROM webhooks WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn record_delivery(
    pool: &SqlitePool,
    webhook_id: &str,
    event: &str,
    status_code: Option<i64>,
    ok: bool,
    error: Option<&str>,
    duration_ms: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO webhook_deliveries (webhook_id, event, status_code, ok, error, duration_ms, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )
    .bind(webhook_id)
    .bind(event)
    .bind(status_code)
    .bind(if ok { 1i64 } else { 0i64 })
    .bind(error)
    .bind(duration_ms)
    .bind(now_rfc3339())
    .execute(pool)
    .await?;
    // Keep only the latest 100 deliveries per webhook.
    sqlx::query(
        "DELETE FROM webhook_deliveries WHERE webhook_id = ?1 AND id NOT IN (
            SELECT id FROM webhook_deliveries WHERE webhook_id = ?1 ORDER BY id DESC LIMIT 100
        )",
    )
    .bind(webhook_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_deliveries(
    pool: &SqlitePool,
    webhook_id: &str,
    limit: i64,
) -> Result<Vec<WebhookDelivery>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, webhook_id, event, status_code, ok, error, duration_ms, created_at
         FROM webhook_deliveries WHERE webhook_id = ?1 ORDER BY id DESC LIMIT ?2",
    )
    .bind(webhook_id)
    .bind(limit.clamp(1, 200))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| WebhookDelivery {
            id: row.get("id"),
            webhook_id: row.get("webhook_id"),
            event: row.get("event"),
            status_code: row.get("status_code"),
            ok: row.get::<i64, _>("ok") != 0,
            error: row.get("error"),
            duration_ms: row.get("duration_ms"),
            created_at: row.get("created_at"),
        })
        .collect())
}
