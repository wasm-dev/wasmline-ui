use sqlx::{Row, SqlitePool};

pub struct StoredAnalysis {
    pub wasm_json: String,
    pub size_json: String,
}

pub async fn get(pool: &SqlitePool, sha256: &str) -> Result<Option<StoredAnalysis>, sqlx::Error> {
    let row = sqlx::query("SELECT wasm_json, size_json FROM analyses WHERE sha256 = ?1")
        .bind(sha256).fetch_optional(pool).await?;
    Ok(row.map(|row| StoredAnalysis { wasm_json: row.get("wasm_json"), size_json: row.get("size_json") }))
}

pub async fn store(pool: &SqlitePool, sha256: &str, wasm_json: &str, size_json: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO analyses (sha256, wasm_json, size_json, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(sha256) DO UPDATE SET wasm_json = excluded.wasm_json, size_json = excluded.size_json, created_at = excluded.created_at",
    ).bind(sha256).bind(wasm_json).bind(size_json).bind(super::now_rfc3339()).execute(pool).await?;
    Ok(())
}
