use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

use super::now_rfc3339;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedKey {
    pub public_key_hex: String,
    pub key_id: Option<String>,
    pub label: String,
    pub created_at: String,
    #[serde(default)]
    pub source: String,
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<TrustedKey>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT public_key_hex, key_id, label, created_at FROM trusted_keys ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| TrustedKey {
            public_key_hex: row.get("public_key_hex"),
            key_id: row.get("key_id"),
            label: row.get("label"),
            created_at: row.get("created_at"),
            source: "database".into(),
        })
        .collect())
}

pub async fn upsert(
    pool: &SqlitePool,
    public_key_hex: &str,
    key_id: Option<&str>,
    label: &str,
) -> Result<TrustedKey, sqlx::Error> {
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO trusted_keys (public_key_hex, key_id, label, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(public_key_hex) DO UPDATE SET
           key_id = excluded.key_id,
           label = excluded.label",
    )
    .bind(public_key_hex)
    .bind(key_id)
    .bind(label)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(TrustedKey {
        public_key_hex: public_key_hex.to_string(),
        key_id: key_id.map(str::to_string),
        label: label.to_string(),
        created_at: now,
        source: "database".into(),
    })
}

pub async fn delete(pool: &SqlitePool, public_key_hex: &str) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM trusted_keys WHERE public_key_hex = ?1")
        .bind(public_key_hex)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
