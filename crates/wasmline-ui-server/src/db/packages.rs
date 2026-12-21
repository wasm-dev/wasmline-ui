use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};

pub struct Package {
    pub sha256: String,
    pub size_bytes: i64,
    pub plugin_id: Option<String>,
    pub version: Option<String>,
    pub report_json: String,
    pub relative_path: String,
    pub created_at: String,
}

impl Package {
    pub fn to_json(&self) -> Value {
        json!({
            "sha256": self.sha256, "sizeBytes": self.size_bytes, "pluginId": self.plugin_id,
            "version": self.version, "relativePath": self.relative_path, "createdAt": self.created_at,
            "report": serde_json::from_str::<Value>(&self.report_json).unwrap_or(Value::Null),
            "downloadUrl": format!("/api/wlm/packages/{}/download", self.sha256),
        })
    }
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Package>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT sha256, size_bytes, plugin_id, version, report_json, relative_path, created_at FROM packages ORDER BY created_at DESC",
    ).fetch_all(pool).await?;
    Ok(rows.iter().map(|row| Package {
        sha256: row.get("sha256"), size_bytes: row.get("size_bytes"), plugin_id: row.get("plugin_id"),
        version: row.get("version"), report_json: row.get("report_json"), relative_path: row.get("relative_path"),
        created_at: row.get("created_at"),
    }).collect())
}

pub async fn store(pool: &SqlitePool, package: &Package) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT OR REPLACE INTO packages (sha256, size_bytes, plugin_id, version, report_json, relative_path, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    ).bind(&package.sha256).bind(package.size_bytes).bind(&package.plugin_id).bind(&package.version)
        .bind(&package.report_json).bind(&package.relative_path).bind(&package.created_at).execute(pool).await?;
    Ok(())
}
