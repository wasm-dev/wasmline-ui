use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::{broadcast, watch, Mutex, Notify, Semaphore};

use wasmline_ui_core::aot::{AotCompatibilityCatalog, AotCompatibilityLock};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub job_id: String,
    pub seq: i64,
    pub line: String,
    pub timestamp: String,
    #[serde(default)]
    pub done: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskProgress {
    pub id: String,
    pub status: String,
    pub version: String,
    pub asset_name: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bytes_per_sec: u64,
    pub percent: Option<f64>,
    pub message: String,
    pub error: Option<String>,
    pub install_path: Option<String>,
    pub started_at: Option<String>,
}

impl Default for UpdateTaskProgress {
    fn default() -> Self {
        Self {
            id: String::new(),
            status: "idle".into(),
            version: String::new(),
            asset_name: String::new(),
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bytes_per_sec: 0,
            percent: None,
            message: String::new(),
            error: None,
            install_path: None,
            started_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompilerDownloadProgress {
    pub key: String,
    pub profile_id: String,
    pub archive_name: String,
    pub build_host: String,
    pub cache_dir: String,
    pub status: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_bytes_per_sec: u64,
    pub percent: f64,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub pool: SqlitePool,
    pub lock: Arc<AotCompatibilityLock>,
    pub catalog: Arc<AotCompatibilityCatalog>,
    pub http: reqwest::Client,
    pub logs_tx: broadcast::Sender<LogEvent>,
    pub cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    pub cancel_notifies: Arc<Mutex<HashMap<String, Arc<Notify>>>>,
    pub build_slots: Arc<Semaphore>,
    /// Submission and graceful stop share this process-local gate.
    pub stopping: Arc<AtomicBool>,
    pub shutdown_notify: Arc<Notify>,
    pub shutdown_tx: watch::Sender<bool>,
    pub restart_requested: Arc<AtomicBool>,
    pub handoff_to_daemon: Arc<AtomicBool>,
    pub restart_endpoint: Arc<Mutex<Option<(String, u16)>>>,
    pub restart_executable: Arc<Mutex<Option<PathBuf>>>,
    pub update_progress: Arc<Mutex<UpdateTaskProgress>>,
    pub update_cancel: Arc<AtomicBool>,
    pub compiler_downloads: Arc<Mutex<HashMap<String, CompilerDownloadProgress>>>,
    pub compiler_cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    pub compiler_locks: Arc<Mutex<HashMap<String, Arc<Mutex<()>>>>>,
    pub aot_cache_hits: Arc<AtomicU64>,
    pub started_at: DateTime<Utc>,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        config.ensure_dirs()?;
        let pool = crate::db::connect(&config.db_path).await?;
        match crate::db::jobs::recover_interrupted_jobs(&pool).await {
            Ok(count) if count > 0 => {
                tracing::warn!(recovered = count, "marked interrupted queued/running jobs from prior session as failed");
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, "failed to recover interrupted jobs at startup");
            }
        }
        let lock = wasmline_ui_core::aot::bundled_lock()?;
        let catalog = lock.release_catalog.clone();
        let http = reqwest::Client::builder()
            .user_agent(concat!("wasmline-ui/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(180))
            .redirect(reqwest::redirect::Policy::limited(6))
            .build()?;
        let (logs_tx, _) = broadcast::channel(2048);
        let (shutdown_tx, _) = watch::channel(false);
        let max_jobs = config.max_concurrent_jobs.max(1);
        Ok(Self {
            config: Arc::new(config),
            pool,
            lock: Arc::new(lock),
            catalog: Arc::new(catalog),
            http,
            logs_tx,
            cancels: Arc::new(Mutex::new(HashMap::new())),
            cancel_notifies: Arc::new(Mutex::new(HashMap::new())),
            build_slots: Arc::new(Semaphore::new(max_jobs)),
            stopping: Arc::new(AtomicBool::new(false)),
            shutdown_notify: Arc::new(Notify::new()),
            shutdown_tx,
            restart_requested: Arc::new(AtomicBool::new(false)),
            handoff_to_daemon: Arc::new(AtomicBool::new(false)),
            restart_endpoint: Arc::new(Mutex::new(None)),
            restart_executable: Arc::new(Mutex::new(None)),
            update_progress: Arc::new(Mutex::new(UpdateTaskProgress::default())),
            update_cancel: Arc::new(AtomicBool::new(false)),
            compiler_downloads: Arc::new(Mutex::new(HashMap::new())),
            compiler_cancels: Arc::new(Mutex::new(HashMap::new())),
            compiler_locks: Arc::new(Mutex::new(HashMap::new())),
            aot_cache_hits: Arc::new(AtomicU64::new(0)),
            started_at: Utc::now(),
        })
    }

    pub async fn compiler_asset_lock(&self, asset_key: &str) -> Arc<Mutex<()>> {
        let mut locks = self.compiler_locks.lock().await;
        locks
            .entry(asset_key.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }
}

/// Isolated regression-test state: one in-memory SQLite connection, no directories
/// or network requests, and offline mode enabled by default.
#[cfg(test)]
pub(crate) async fn test_state() -> AppState {
    use std::path::PathBuf;
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use crate::config::{CommonArgs, ServeArgs};

    let config = Config::from_serve(ServeArgs {
        host: Some("127.0.0.1".into()),
        port: Some(8787),
        open: false,
        common: CommonArgs {
            wasmline_home: Some(PathBuf::from("/unused/wasmline-ui-regression")),
            token: Some("test-token".into()),
            offline: true,
            max_upload_bytes: 4096,
            max_concurrent_jobs: 1,
            compile_timeout_secs: 60,
            ..CommonArgs::default()
        },
    });
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(":memory:")
                .create_if_missing(true),
        )
        .await
        .unwrap();
    crate::db::migrate(&pool).await.unwrap();
    let lock = wasmline_ui_core::aot::bundled_lock().unwrap();
    let catalog = lock.release_catalog.clone();
    let (logs_tx, _) = broadcast::channel(2048);
    let (shutdown_tx, _) = watch::channel(false);
    AppState {
        config: Arc::new(config),
        pool,
        lock: Arc::new(lock),
        catalog: Arc::new(catalog),
        http: reqwest::Client::builder().build().unwrap(),
        logs_tx,
        cancels: Arc::new(Mutex::new(HashMap::new())),
        cancel_notifies: Arc::new(Mutex::new(HashMap::new())),
        build_slots: Arc::new(Semaphore::new(1)),
        stopping: Arc::new(AtomicBool::new(false)),
        shutdown_notify: Arc::new(Notify::new()),
        shutdown_tx,
        restart_requested: Arc::new(AtomicBool::new(false)),
        handoff_to_daemon: Arc::new(AtomicBool::new(false)),
        restart_endpoint: Arc::new(Mutex::new(None)),
        restart_executable: Arc::new(Mutex::new(None)),
        update_progress: Arc::new(Mutex::new(UpdateTaskProgress::default())),
        update_cancel: Arc::new(AtomicBool::new(false)),
        compiler_downloads: Arc::new(Mutex::new(HashMap::new())),
        compiler_cancels: Arc::new(Mutex::new(HashMap::new())),
        compiler_locks: Arc::new(Mutex::new(HashMap::new())),
        aot_cache_hits: Arc::new(AtomicU64::new(0)),
        started_at: Utc::now(),
    }
}
