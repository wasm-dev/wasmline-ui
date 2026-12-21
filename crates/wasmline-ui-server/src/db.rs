//! Connection and unchanged schema; domain modules own SQL and row projections.

pub mod analyses;
pub mod artifacts;
pub mod jobs;
pub mod packages;
pub mod settings;
pub mod stats;

use std::path::Path;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

pub async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await?;
    migrate(&pool).await?;
    Ok(pool)
}

pub(crate) async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let statements = [
        "CREATE TABLE IF NOT EXISTS jobs (
            id TEXT PRIMARY KEY,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            input_name TEXT NOT NULL,
            input_sha256 TEXT NOT NULL,
            input_size INTEGER NOT NULL,
            request_json TEXT NOT NULL,
            record_json TEXT,
            error TEXT,
            logs TEXT NOT NULL DEFAULT ''
        )",
        "CREATE TABLE IF NOT EXISTS artifacts (
            sha256 TEXT PRIMARY KEY,
            size_bytes INTEGER NOT NULL,
            format TEXT NOT NULL,
            backend TEXT,
            profile_id TEXT,
            requested_target TEXT,
            normalized_target TEXT,
            source_job TEXT,
            source_input_sha256 TEXT,
            relative_path TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS analyses (
            sha256 TEXT PRIMARY KEY,
            wasm_json TEXT NOT NULL,
            size_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS packages (
            sha256 TEXT PRIMARY KEY,
            size_bytes INTEGER NOT NULL,
            plugin_id TEXT,
            version TEXT,
            report_json TEXT NOT NULL,
            relative_path TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
    ];
    for statement in statements {
        sqlx::query(statement).execute(pool).await?;
    }
    Ok(())
}

pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}
