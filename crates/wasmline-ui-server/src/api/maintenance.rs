use std::collections::HashSet;
use std::path::Path;

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::state::AppState;
use crate::storage::directory_size;
use super::error::{ApiError, ApiResult};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupRequest {
    #[serde(default)]
    pub targets: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StorageOverview {
    process: ProcessMemory,
    database: DatabaseOverview,
    directories: DirectoriesOverview,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcessMemory {
    rss_bytes: Option<u64>,
    active_jobs: usize,
    max_concurrent_jobs: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DatabaseOverview {
    bytes: u64,
    analysis_count: i64,
    analysis_bytes: i64,
    job_count: i64,
    active_job_count: i64,
    artifact_count: i64,
    package_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DirectoriesOverview {
    compiler_cache_bytes: u64,
    artifacts_bytes: u64,
    packages_bytes: u64,
    job_inputs_bytes: u64,
    temp_bytes: u64,
}

fn current_rss_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;
                return Some(kb * 1024);
            }
        }
        None
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

fn is_temp_entry_name(name: &str) -> bool {
    name.ends_with(".tmp") || name.starts_with(".download-") || name.starts_with(".install-")
}

fn measure_temp_entries(root: &Path) -> u64 {
    fn walk(path: &Path, total: &mut u64) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let entry_path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if is_temp_entry_name(&name) {
                if entry_path.is_dir() {
                    *total += directory_size(&entry_path);
                } else if let Ok(meta) = entry.metadata() {
                    *total += meta.len();
                }
            } else if entry_path.is_dir() {
                walk(&entry_path, total);
            }
        }
    }
    let mut total = 0;
    walk(root, &mut total);
    total
}

fn remove_temp_entries(root: &Path) -> u64 {
    fn walk(path: &Path, freed: &mut u64) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let entry_path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if is_temp_entry_name(&name) {
                if entry_path.is_dir() {
                    let size = directory_size(&entry_path);
                    if std::fs::remove_dir_all(&entry_path).is_ok() {
                        *freed += size;
                    }
                } else if let Ok(meta) = entry.metadata() {
                    let size = meta.len();
                    if std::fs::remove_file(&entry_path).is_ok() {
                        *freed += size;
                    }
                }
            } else if entry_path.is_dir() {
                walk(&entry_path, freed);
            }
        }
    }
    let mut freed = 0;
    walk(root, &mut freed);
    freed
}

fn db_disk_bytes(db_path: &Path) -> u64 {
    let mut total = std::fs::metadata(db_path).map(|m| m.len()).unwrap_or(0);
    for suffix in ["-wal", "-shm"] {
        let mut sibling = db_path.as_os_str().to_os_string();
        sibling.push(suffix);
        if let Ok(meta) = std::fs::metadata(Path::new(&sibling)) {
            total += meta.len();
        }
    }
    total
}

async fn collect_overview(state: &AppState) -> Result<StorageOverview, sqlx::Error> {
    let stats = crate::db::stats::snapshot(&state.pool).await?;
    let (analysis_count, analysis_bytes) = crate::db::analyses::stats(&state.pool).await?;
    let max_concurrent = state.config.max_concurrent_jobs.max(1);
    let active_slots = max_concurrent.saturating_sub(state.build_slots.available_permits());
    let temp_bytes = measure_temp_entries(&state.config.cache_dir)
        + measure_temp_entries(&state.config.artifacts_dir)
        + measure_temp_entries(&state.config.packages_dir)
        + measure_temp_entries(&state.config.jobs_dir);

    Ok(StorageOverview {
        process: ProcessMemory {
            rss_bytes: current_rss_bytes(),
            active_jobs: active_slots.max(stats.jobs.active.max(0) as usize),
            max_concurrent_jobs: max_concurrent,
        },
        database: DatabaseOverview {
            bytes: db_disk_bytes(&state.config.db_path),
            analysis_count,
            analysis_bytes,
            job_count: stats.jobs.total,
            active_job_count: stats.jobs.active,
            artifact_count: stats.artifacts.total,
            package_count: stats.packages,
        },
        directories: DirectoriesOverview {
            compiler_cache_bytes: directory_size(&state.config.cache_dir),
            artifacts_bytes: directory_size(&state.config.artifacts_dir),
            packages_bytes: directory_size(&state.config.packages_dir),
            job_inputs_bytes: directory_size(&state.config.jobs_dir),
            temp_bytes,
        },
    })
}

pub async fn storage_overview(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let overview = collect_overview(&state).await?;
    Ok(Json(serde_json::to_value(overview).unwrap_or_else(|_| json!({}))))
}

pub async fn cleanup(
    State(state): State<AppState>,
    Json(request): Json<CleanupRequest>,
) -> ApiResult<Json<Value>> {
    if request.targets.is_empty() {
        return Err(ApiError::bad_request("at least one cleanup target is required"));
    }

    let valid_targets = [
        "analysisCache",
        "jobInputs",
        "tempFiles",
        "compilerCache",
        "vacuumDb",
    ];
    for target in &request.targets {
        if !valid_targets.contains(&target.as_str()) {
            return Err(ApiError::bad_request(format!(
                "unsupported cleanup target '{target}'"
            )));
        }
    }

    let active_ids: HashSet<String> = crate::db::jobs::active_ids(&state.pool)
        .await?
        .into_iter()
        .collect();
    let has_active_builds = !active_ids.is_empty()
        || state.build_slots.available_permits() < state.config.max_concurrent_jobs.max(1);

    let mut freed_bytes: u64 = 0;
    let mut cleared: Vec<String> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();

    for target in &request.targets {
        if !seen.insert(target.as_str()) {
            continue;
        }
        match target.as_str() {
            "analysisCache" => {
                let (_, before_bytes) = crate::db::analyses::stats(&state.pool).await?;
                let removed = crate::db::analyses::clear_all(&state.pool).await?;
                if removed > 0 {
                    freed_bytes += before_bytes.max(0) as u64;
                }
                cleared.push("analysisCache".into());
            }
            "jobInputs" => {
                if let Ok(entries) = std::fs::read_dir(&state.config.jobs_dir) {
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        if active_ids.contains(&name) {
                            continue;
                        }
                        let path = entry.path();
                        if path.is_dir() {
                            let size = directory_size(&path);
                            if std::fs::remove_dir_all(&path).is_ok() {
                                freed_bytes += size;
                            }
                        } else if let Ok(meta) = entry.metadata() {
                            let size = meta.len();
                            if std::fs::remove_file(&path).is_ok() {
                                freed_bytes += size;
                            }
                        }
                    }
                }
                cleared.push("jobInputs".into());
            }
            "tempFiles" => {
                for dir in [
                    &state.config.cache_dir,
                    &state.config.artifacts_dir,
                    &state.config.packages_dir,
                    &state.config.jobs_dir,
                ] {
                    freed_bytes += remove_temp_entries(dir);
                }
                cleared.push("tempFiles".into());
            }
            "compilerCache" => {
                if has_active_builds {
                    return Err(ApiError::bad_request(
                        "cannot clear compiler cache while build jobs are active",
                    ));
                }
                if let Ok(entries) = std::fs::read_dir(&state.config.cache_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_dir() {
                            let size = directory_size(&path);
                            if std::fs::remove_dir_all(&path).is_ok() {
                                freed_bytes += size;
                            }
                        } else if let Ok(meta) = entry.metadata() {
                            let size = meta.len();
                            if std::fs::remove_file(&path).is_ok() {
                                freed_bytes += size;
                            }
                        }
                    }
                }
                cleared.push("compilerCache".into());
            }
            "vacuumDb" => {
                let before = db_disk_bytes(&state.config.db_path);
                let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
                    .execute(&state.pool)
                    .await;
                sqlx::query("VACUUM").execute(&state.pool).await?;
                let after = db_disk_bytes(&state.config.db_path);
                freed_bytes += before.saturating_sub(after);
                cleared.push("vacuumDb".into());
            }
            _ => {}
        }
    }

    let storage = collect_overview(&state).await?;
    Ok(Json(json!({
        "ok": true,
        "cleared": cleared,
        "freedBytes": freed_bytes,
        "storage": storage,
    })))
}
