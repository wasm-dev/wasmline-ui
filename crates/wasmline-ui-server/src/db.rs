//! Connection, schema, and indexes; domain modules own SQL and row projections.

pub mod analyses;
pub mod artifacts;
pub mod audit;
pub mod jobs;
pub mod keys;
pub mod packages;
pub mod presets;
pub mod settings;
pub mod stats;
pub mod webhooks;

use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;

pub async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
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
        "CREATE TABLE IF NOT EXISTS job_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            job_id TEXT NOT NULL,
            seq INTEGER NOT NULL,
            timestamp TEXT NOT NULL,
            line TEXT NOT NULL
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
        "CREATE TABLE IF NOT EXISTS build_presets (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            config_json TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS trusted_keys (
            public_key_hex TEXT PRIMARY KEY,
            key_id TEXT,
            label TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS webhooks (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            url TEXT NOT NULL,
            secret TEXT,
            events_json TEXT NOT NULL,
            enabled INTEGER NOT NULL DEFAULT 1,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS webhook_deliveries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            webhook_id TEXT NOT NULL,
            event TEXT NOT NULL,
            status_code INTEGER,
            ok INTEGER NOT NULL,
            error TEXT,
            duration_ms INTEGER NOT NULL,
            created_at TEXT NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS audit_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            action TEXT NOT NULL,
            resource_type TEXT NOT NULL,
            resource_id TEXT,
            status TEXT NOT NULL,
            detail_json TEXT
        )",
        "CREATE INDEX IF NOT EXISTS idx_jobs_created_at ON jobs (created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs (status)",
        "CREATE INDEX IF NOT EXISTS idx_jobs_input_sha256 ON jobs (input_sha256)",
        "CREATE INDEX IF NOT EXISTS idx_job_logs_job_seq ON job_logs (job_id, seq)",
        "CREATE INDEX IF NOT EXISTS idx_artifacts_source_input ON artifacts (source_input_sha256)",
        "CREATE INDEX IF NOT EXISTS idx_artifacts_created_at ON artifacts (created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_packages_plugin_created ON packages (plugin_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_webhook_deliveries_hook ON webhook_deliveries (webhook_id, id DESC)",
        "CREATE INDEX IF NOT EXISTS idx_audit_logs_ts ON audit_logs (id DESC)",
        "CREATE INDEX IF NOT EXISTS idx_audit_logs_action ON audit_logs (action)",
    ];
    for statement in statements {
        sqlx::query(statement).execute(pool).await?;
    }
    Ok(())
}

pub fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}
