use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tokio::sync::{broadcast, Mutex, Semaphore};

use wasmline_ui_core::aot::{AotCompatibilityCatalog, AotCompatibilityLock};

use crate::config::Config;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub job_id: String,
    pub line: String,
    pub timestamp: String,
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
    pub build_slots: Arc<Semaphore>,
}

impl AppState {
    pub async fn new(config: Config) -> anyhow::Result<Self> {
        config.ensure_dirs()?;
        let pool = crate::db::connect(&config.db_path).await?;
        let lock = wasmline_ui_core::aot::bundled_lock()?;
        let catalog = lock.release_catalog.clone();
        let http = reqwest::Client::builder()
            .user_agent("wasmline-ui/0.1.0")
            .timeout(std::time::Duration::from_secs(180))
            .redirect(reqwest::redirect::Policy::limited(6))
            .build()?;
        let (logs_tx, _) = broadcast::channel(1024);
        let max_jobs = config.max_concurrent_jobs.max(1);
        Ok(Self {
            config: Arc::new(config),
            pool,
            lock: Arc::new(lock),
            catalog: Arc::new(catalog),
            http,
            logs_tx,
            cancels: Arc::new(Mutex::new(HashMap::new())),
            build_slots: Arc::new(Semaphore::new(max_jobs)),
        })
    }
}
