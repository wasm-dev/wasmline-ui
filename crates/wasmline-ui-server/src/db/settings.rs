use sqlx::SqlitePool;

/// UI JSON is global persisted data, not a replacement for the running Config.
pub async fn read_ui(pool: &SqlitePool) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT value FROM settings WHERE key = 'ui'").fetch_optional(pool).await
}

pub async fn write_ui(pool: &SqlitePool, value: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES ('ui', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    ).bind(value).execute(pool).await?;
    Ok(())
}
