use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};

use super::now_rfc3339;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildPreset {
    pub id: String,
    pub name: String,
    pub description: String,
    pub config: Value,
    pub created_at: String,
    pub updated_at: String,
}

impl BuildPreset {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Self {
        let config_json: String = row.get("config_json");
        Self {
            id: row.get("id"),
            name: row.get("name"),
            description: row.get("description"),
            config: serde_json::from_str(&config_json).unwrap_or_else(|_| json!({})),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<BuildPreset>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, description, config_json, created_at, updated_at FROM build_presets ORDER BY updated_at DESC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(BuildPreset::from_row).collect())
}

pub async fn get(pool: &SqlitePool, id: &str) -> Result<Option<BuildPreset>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, name, description, config_json, created_at, updated_at FROM build_presets WHERE id = ?1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(BuildPreset::from_row))
}

pub async fn find_by_name(
    pool: &SqlitePool,
    name: &str,
) -> Result<Option<BuildPreset>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, name, description, config_json, created_at, updated_at FROM build_presets WHERE lower(trim(name)) = lower(trim(?1)) LIMIT 1",
    )
    .bind(name)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(BuildPreset::from_row))
}

pub async fn upsert(
    pool: &SqlitePool,
    id: &str,
    name: &str,
    description: &str,
    config: &Value,
) -> Result<BuildPreset, sqlx::Error> {
    let now = now_rfc3339();
    let config_json = serde_json::to_string(config).unwrap_or_else(|_| "{}".into());
    sqlx::query(
        "INSERT INTO build_presets (id, name, description, config_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)
         ON CONFLICT(id) DO UPDATE SET
           name = excluded.name,
           description = excluded.description,
           config_json = excluded.config_json,
           updated_at = excluded.updated_at",
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .bind(&config_json)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(get(pool, id).await?.unwrap())
}

pub async fn delete(pool: &SqlitePool, id: &str) -> Result<bool, sqlx::Error> {
    let res = sqlx::query("DELETE FROM build_presets WHERE id = ?1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}
