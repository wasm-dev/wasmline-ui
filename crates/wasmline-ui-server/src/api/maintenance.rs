use std::collections::HashSet;
use std::path::Path;

use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::error::{ApiError, ApiResult};
use crate::state::AppState;
use crate::storage::{artifact_path, directory_size};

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
    orphan_artifact_count: i64,
    orphan_artifact_bytes: u64,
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

pub(crate) fn current_rss_bytes() -> Option<u64> {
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
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &std::process::id().to_string()])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let kb = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u64>()
            .ok()?;
        Some(kb * 1024)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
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
    let orphans = crate::db::artifacts::list_orphans(&state.pool)
        .await
        .unwrap_or_default();
    let orphan_artifact_count = orphans.len() as i64;
    let orphan_artifact_bytes: u64 = orphans
        .iter()
        .map(|a| a.size_bytes.max(0) as u64)
        .sum();
    let max_concurrent = state.config.max_concurrent_jobs.max(1);
    let active_slots = max_concurrent.saturating_sub(state.build_slots.available_permits());

    let cache_dir = state.config.cache_dir.clone();
    let artifacts_dir = state.config.artifacts_dir.clone();
    let packages_dir = state.config.packages_dir.clone();
    let jobs_dir = state.config.jobs_dir.clone();
    let db_path = state.config.db_path.clone();

    let (rss, db_bytes, dirs) = tokio::task::spawn_blocking(move || {
        let temp_bytes = measure_temp_entries(&cache_dir)
            + measure_temp_entries(&artifacts_dir)
            + measure_temp_entries(&packages_dir)
            + measure_temp_entries(&jobs_dir);
        let dirs = DirectoriesOverview {
            compiler_cache_bytes: directory_size(&cache_dir),
            artifacts_bytes: directory_size(&artifacts_dir),
            packages_bytes: directory_size(&packages_dir),
            job_inputs_bytes: directory_size(&jobs_dir),
            temp_bytes,
        };
        (current_rss_bytes(), db_disk_bytes(&db_path), dirs)
    })
    .await
    .unwrap_or((
        None,
        0,
        DirectoriesOverview {
            compiler_cache_bytes: 0,
            artifacts_bytes: 0,
            packages_bytes: 0,
            job_inputs_bytes: 0,
            temp_bytes: 0,
        },
    ));

    Ok(StorageOverview {
        process: ProcessMemory {
            rss_bytes: rss,
            active_jobs: active_slots.max(stats.jobs.active.max(0) as usize),
            max_concurrent_jobs: max_concurrent,
        },
        database: DatabaseOverview {
            bytes: db_bytes,
            analysis_count,
            analysis_bytes,
            job_count: stats.jobs.total,
            active_job_count: stats.jobs.active,
            artifact_count: stats.artifacts.total,
            orphan_artifact_count,
            orphan_artifact_bytes,
            package_count: stats.packages,
        },
        directories: dirs,
    })
}

pub async fn storage_overview(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let overview = collect_overview(&state).await?;
    Ok(Json(
        serde_json::to_value(overview).unwrap_or_else(|_| json!({})),
    ))
}

pub async fn cleanup(
    State(state): State<AppState>,
    Json(request): Json<CleanupRequest>,
) -> ApiResult<Json<Value>> {
    if request.targets.is_empty() {
        return Err(ApiError::bad_request(
            "at least one cleanup target is required",
        ));
    }

    let valid_targets = [
        "analysisCache",
        "jobInputs",
        "tempFiles",
        "compilerCache",
        "orphanArtifacts",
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
                let jobs_dir = state.config.jobs_dir.clone();
                let active_clone = active_ids.clone();
                let freed = tokio::task::spawn_blocking(move || {
                    let mut sum = 0u64;
                    if let Ok(entries) = std::fs::read_dir(&jobs_dir) {
                        for entry in entries.flatten() {
                            let name = entry.file_name().to_string_lossy().to_string();
                            if active_clone.contains(&name) {
                                continue;
                            }
                            let path = entry.path();
                            if path.is_dir() {
                                let size = directory_size(&path);
                                if std::fs::remove_dir_all(&path).is_ok() {
                                    sum += size;
                                }
                            } else if let Ok(meta) = entry.metadata() {
                                let size = meta.len();
                                if std::fs::remove_file(&path).is_ok() {
                                    sum += size;
                                }
                            }
                        }
                    }
                    sum
                })
                .await
                .unwrap_or(0);
                freed_bytes += freed;
                cleared.push("jobInputs".into());
            }
            "tempFiles" => {
                let dirs = [
                    state.config.cache_dir.clone(),
                    state.config.artifacts_dir.clone(),
                    state.config.packages_dir.clone(),
                    state.config.jobs_dir.clone(),
                ];
                let freed = tokio::task::spawn_blocking(move || {
                    dirs.iter().map(|d| remove_temp_entries(d)).sum::<u64>()
                })
                .await
                .unwrap_or(0);
                freed_bytes += freed;
                cleared.push("tempFiles".into());
            }
            "orphanArtifacts" => {
                if has_active_builds {
                    return Err(ApiError::bad_request(
                        "cannot prune orphan artifacts while build jobs are active",
                    ));
                }
                let orphans = crate::db::artifacts::list_orphans(&state.pool).await?;
                for orphan in orphans {
                    if let Ok(path) = artifact_path(
                        &state.config,
                        &orphan.relative_path,
                        &orphan.sha256,
                        &orphan.format,
                    ) {
                        let _ = tokio::fs::remove_file(&path).await;
                    }
                    crate::db::artifacts::delete(&state.pool, &orphan.sha256).await?;
                    freed_bytes += orphan.size_bytes.max(0) as u64;
                }
                cleared.push("orphanArtifacts".into());
            }
            "compilerCache" => {
                if has_active_builds {
                    return Err(ApiError::bad_request(
                        "cannot clear compiler cache while build jobs are active",
                    ));
                }
                let cache_dir = state.config.cache_dir.clone();
                let freed = tokio::task::spawn_blocking(move || {
                    let mut sum = 0u64;
                    if let Ok(entries) = std::fs::read_dir(&cache_dir) {
                        for entry in entries.flatten() {
                            let path = entry.path();
                            if path.is_dir() {
                                let size = directory_size(&path);
                                if std::fs::remove_dir_all(&path).is_ok() {
                                    sum += size;
                                }
                            } else if let Ok(meta) = entry.metadata() {
                                let size = meta.len();
                                if std::fs::remove_file(&path).is_ok() {
                                    sum += size;
                                }
                            }
                        }
                    }
                    sum
                })
                .await
                .unwrap_or(0);
                freed_bytes += freed;
                cleared.push("compilerCache".into());
            }
            "vacuumDb" => {
                let db_path = state.config.db_path.clone();
                let before = db_disk_bytes(&db_path);
                let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
                    .execute(&state.pool)
                    .await;
                sqlx::query("VACUUM").execute(&state.pool).await?;
                let after = db_disk_bytes(&db_path);
                freed_bytes += before.saturating_sub(after);
                cleared.push("vacuumDb".into());
            }
            _ => {}
        }
    }

    crate::db::audit::record(
        &state.pool,
        "maintenance.cleanup",
        "storage",
        None,
        "ok",
        Some(json!({ "cleared": cleared, "freedBytes": freed_bytes })),
    )
    .await;

    let storage = collect_overview(&state).await?;
    Ok(Json(json!({
        "ok": true,
        "cleared": cleared,
        "freedBytes": freed_bytes,
        "storage": storage,
    })))
}

pub async fn backup_export(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let ui_settings: Value = crate::db::settings::read_ui(&state.pool)
        .await?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));
    let presets = crate::db::presets::list(&state.pool).await?;
    let trusted_keys = crate::db::keys::list(&state.pool).await?;
    let webhooks: Vec<Value> = crate::db::webhooks::list(&state.pool)
        .await?
        .iter()
        .map(|h| h.to_public_json())
        .collect();
    Ok(Json(json!({
        "schemaVersion": 1,
        "exportedAt": crate::db::now_rfc3339(),
        "version": env!("CARGO_PKG_VERSION"),
        "uiSettings": ui_settings,
        "presets": presets,
        "trustedKeys": trusted_keys,
        "webhooks": webhooks,
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BackupRestorePayload {
    pub ui_settings: Option<Value>,
    pub presets: Option<Vec<Value>>,
    pub trusted_keys: Option<Vec<Value>>,
}

pub async fn backup_restore(
    State(state): State<AppState>,
    Json(payload): Json<BackupRestorePayload>,
) -> ApiResult<Json<Value>> {
    let mut restored_presets = 0usize;
    let mut restored_keys = 0usize;
    let mut restored_settings = false;

    if let Some(ui) = payload.ui_settings {
        if ui.is_object() {
            crate::db::settings::write_ui(&state.pool, &serde_json::to_string(&ui)?).await?;
            restored_settings = true;
        }
    }
    if let Some(presets) = payload.presets {
        for item in presets {
            let name = item.get("name").and_then(Value::as_str).unwrap_or("").trim();
            if name.is_empty() {
                continue;
            }
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            let description = item
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            let config = item.get("config").cloned().unwrap_or_else(|| json!({}));
            crate::db::presets::upsert(&state.pool, &id, name, description, &config).await?;
            restored_presets += 1;
        }
    }
    if let Some(keys) = payload.trusted_keys {
        for item in keys {
            let raw_hex = item
                .get("publicKeyHex")
                .and_then(Value::as_str)
                .unwrap_or("");
            if let Ok(normalized) = wasmline_ui_core::manifest::validate_public_key_hex(raw_hex) {
                let key_id = item.get("keyId").and_then(Value::as_str);
                let label = item
                    .get("label")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("Imported key");
                crate::db::keys::upsert(&state.pool, &normalized, key_id, label).await?;
                restored_keys += 1;
            }
        }
    }

    crate::db::audit::record(
        &state.pool,
        "maintenance.restore",
        "backup",
        None,
        "ok",
        Some(json!({
            "restoredSettings": restored_settings,
            "restoredPresets": restored_presets,
            "restoredKeys": restored_keys,
        })),
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "restoredSettings": restored_settings,
        "restoredPresets": restored_presets,
        "restoredKeys": restored_keys,
    })))
}
