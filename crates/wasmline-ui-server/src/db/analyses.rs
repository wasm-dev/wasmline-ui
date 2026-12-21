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

pub async fn stats(pool: &SqlitePool) -> Result<(i64, i64), sqlx::Error> {
    let row = sqlx::query(
        "SELECT COUNT(*) AS total, COALESCE(SUM(LENGTH(CAST(wasm_json AS BLOB)) + LENGTH(CAST(size_json AS BLOB))), 0) AS bytes FROM analyses",
    )
    .fetch_one(pool)
    .await?;
    Ok((row.get("total"), row.get("bytes")))
}

pub async fn clear_all(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM analyses").execute(pool).await?;
    Ok(result.rows_affected())
}
