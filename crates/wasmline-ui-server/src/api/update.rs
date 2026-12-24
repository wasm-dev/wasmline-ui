use std::path::PathBuf;
use std::sync::atomic::Ordering;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::daemon;
use crate::state::{AppState, UpdateTaskProgress};
use crate::update::{self, ApplyUpdateResult, UpdateCheckResult};
use super::error::{ApiError, ApiResult};

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckQuery {
    pub mirror: Option<String>,
    #[serde(default)]
    pub force: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplyRequest {
    pub mirror: Option<String>,
    #[serde(default)]
    pub force: bool,
    #[serde(default)]
    pub install_to_user: bool,
}

fn should_install_to_user(requested: bool) -> bool {
    let current_writable = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.canonicalize().ok().or(Some(exe)))
        .and_then(|exe| exe.parent().map(update::is_dir_writable))
        .unwrap_or(false);
    requested || (!current_writable && update::user_install_path().is_some())
}

fn schedule_restart_into(state: AppState, installed_path: PathBuf) -> bool {
    let daemon_status = daemon::inspect_status();
    let daemon_synced = daemon::sync_unit_if_installed_with_exe(
        &state.config.host,
        state.config.port,
        &state.config.wasmline_home,
        Some(&installed_path),
    )
    .unwrap_or(false);
    let restart_via_daemon = daemon_status.running_under_daemon && daemon_synced;

    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(350)).await;
        if restart_via_daemon {
            if let Err(error) = daemon::restart_service() {
                tracing::error!(?error, "daemon restart after update failed; falling back to exec");
                *state.restart_executable.lock().await = Some(installed_path);
                state.restart_requested.store(true, Ordering::SeqCst);
                state.shutdown_notify.notify_one();
            }
        } else {
            *state.restart_executable.lock().await = Some(installed_path);
            state.restart_requested.store(true, Ordering::SeqCst);
            state.shutdown_notify.notify_one();
        }
    });

    restart_via_daemon
}

#[derive(rust_embed::RustEmbed)]
#[folder = "../../changelog/"]
struct ChangelogAssets;

fn parse_semver_key(version: &str) -> (u64, u64, u64, String) {
    let core = version.split('-').next().unwrap_or(version);
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch, version.to_string())
}

fn strip_leading_title(markdown: &str) -> String {
    let mut lines = markdown.lines().peekable();
    if let Some(first) = lines.peek() {
        if first.trim_start().starts_with("# ") {
            lines.next();
        }
    }
    lines.collect::<Vec<_>>().join("\n").trim().to_string()
}

fn load_bundled_changelog_entries() -> Vec<Value> {
    let mut entries: Vec<((u64, u64, u64, String), Value)> = Vec::new();
    for path in ChangelogAssets::iter() {
        if !path.ends_with(".md") {
            continue;
        }
        let Some(file) = ChangelogAssets::get(&path) else {
            continue;
        };
        let Ok(markdown) = std::str::from_utf8(file.data.as_ref()) else {
            continue;
        };
        let file_name = path.rsplit('/').next().unwrap_or("");
        let stem = file_name.strip_suffix(".md").unwrap_or(file_name);
        let version = stem.trim_start_matches(['v', 'V']);
        if version.is_empty() || !version.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        let body = strip_leading_title(markdown);
        let tag_name = format!("v{version}");
        entries.push((
            parse_semver_key(version),
            json!({
                "tagName": tag_name,
                "version": version,
                "body": body,
            }),
        ));
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0));
    entries.into_iter().map(|(_, value)| value).collect()
}

pub async fn changelog_history() -> ApiResult<Json<Value>> {
    let releases = load_bundled_changelog_entries();
    Ok(Json(json!({
        "currentVersion": env!("CARGO_PKG_VERSION"),
        "releases": releases,
    })))
}

pub async fn update_check(
    State(state): State<AppState>,
    Query(query): Query<UpdateCheckQuery>,
) -> ApiResult<Json<UpdateCheckResult>> {
    if state.config.offline {
        return Err(ApiError::bad_request(
            "offline mode is enabled; remote update checks are disabled",
        ));
    }
    let result = update::check_latest(
        &state.http,
        state.config.github_token.as_deref(),
        query.mirror.as_deref(),
        None,
        query.force,
    )
    .await
    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
    Ok(Json(result))
}

pub async fn update_progress(State(state): State<AppState>) -> ApiResult<Json<UpdateTaskProgress>> {
    let snapshot = state.update_progress.lock().await.clone();
    Ok(Json(snapshot))
}

pub async fn update_cancel(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    state.update_cancel.store(true, Ordering::SeqCst);
    let mut guard = state.update_progress.lock().await;
    if matches!(guard.status.as_str(), "downloading" | "verifying" | "starting") {
        guard.status = "cancelled".into();
        guard.speed_bytes_per_sec = 0;
        guard.message = "Update download cancelled".into();
    }
    Ok(Json(json!({ "ok": true, "task": guard.clone() })))
}

pub async fn update_start(
    State(state): State<AppState>,
    Json(request): Json<UpdateApplyRequest>,
) -> ApiResult<Json<Value>> {
    if state.config.offline {
        return Err(ApiError::bad_request(
            "offline mode is enabled; remote updates are disabled",
        ));
    }

    {
        let current = state.update_progress.lock().await;
        if matches!(current.status.as_str(), "starting" | "downloading" | "verifying" | "installing" | "restarting") {
            return Ok(Json(json!({ "ok": true, "task": current.clone() })));
        }
    }

    let install_to_user = should_install_to_user(request.install_to_user);
    state.update_cancel.store(false, Ordering::SeqCst);

    let task = UpdateTaskProgress {
        id: uuid::Uuid::new_v4().to_string(),
        status: "starting".into(),
        version: String::new(),
        asset_name: String::new(),
        downloaded_bytes: 0,
        total_bytes: None,
        speed_bytes_per_sec: 0,
        percent: Some(0.0),
        message: "Preparing update download…".into(),
        error: None,
        install_path: None,
        started_at: Some(Utc::now().to_rfc3339()),
    };
    *state.update_progress.lock().await = task.clone();

    let bg_state = state.clone();
    let mirror = request.mirror.clone();
    let force = request.force;
    tokio::spawn(async move {
        let outcome = update::download_and_install_with_progress(
            &bg_state.http,
            bg_state.config.github_token.as_deref(),
            mirror.as_deref(),
            force,
            None,
            install_to_user,
            Some(bg_state.update_progress.clone()),
            Some(bg_state.update_cancel.clone()),
        )
        .await;

        match outcome {
            Ok(result) if result.updated => {
                let installed_path = PathBuf::from(&result.install_path);
                {
                    let mut guard = bg_state.update_progress.lock().await;
                    guard.status = "restarting".into();
                    guard.version = result.new_version.clone();
                    guard.install_path = Some(result.install_path.clone());
                    guard.percent = Some(100.0);
                    guard.speed_bytes_per_sec = 0;
                    guard.message = format!("Installed v{}; restarting server…", result.new_version);
                }
                schedule_restart_into(bg_state.clone(), installed_path);
            }
            Ok(result) => {
                let mut guard = bg_state.update_progress.lock().await;
                guard.status = "completed".into();
                guard.version = result.new_version;
                guard.percent = Some(100.0);
                guard.speed_bytes_per_sec = 0;
                guard.message = result.message;
            }
            Err(error) => {
                let cancelled = bg_state.update_cancel.load(Ordering::SeqCst);
                let mut guard = bg_state.update_progress.lock().await;
                guard.speed_bytes_per_sec = 0;
                if cancelled {
                    guard.status = "cancelled".into();
                    guard.message = "Update download cancelled".into();
                    guard.error = None;
                } else {
                    guard.status = "failed".into();
                    guard.error = Some(format!("{error:#}"));
                    guard.message = format!("{error:#}");
                }
            }
        }
    });

    Ok(Json(json!({ "ok": true, "task": task })))
}

pub async fn update_apply(
    State(state): State<AppState>,
    Json(request): Json<UpdateApplyRequest>,
) -> ApiResult<Json<ApplyUpdateResult>> {
    if state.config.offline {
        return Err(ApiError::bad_request(
            "offline mode is enabled; remote updates are disabled",
        ));
    }

    let install_to_user = should_install_to_user(request.install_to_user);
    let mut result = update::download_and_install(
        &state.http,
        state.config.github_token.as_deref(),
        request.mirror.as_deref(),
        request.force,
        None,
        install_to_user,
    )
    .await
    .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;

    if result.updated {
        let installed_path = PathBuf::from(&result.install_path);
        let restarted_service = schedule_restart_into(state.clone(), installed_path);
        result.restarting = true;
        result.restarted_service = restarted_service;
    }
    Ok(Json(result))
}
