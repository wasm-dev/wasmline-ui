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

const CHANGELOG_1_0: &str = include_str!("../../../../changelog/1/0/CHANGELOG.md");
const CHANGELOG_0_1: &str = include_str!("../../../../changelog/0/1/CHANGELOG.md");

fn parse_changelog_entries(markdown: &str) -> Vec<Value> {
    let mut entries = Vec::new();
    let mut current_tag: Option<String> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    let flush = |entries: &mut Vec<Value>, tag: Option<String>, lines: &mut Vec<&str>| {
        if let Some(tag_name) = tag {
            let body = lines.join("\n").trim().to_string();
            let version = tag_name.trim_start_matches(['v', 'V']).to_string();
            entries.push(json!({
                "tagName": tag_name,
                "version": version,
                "body": body,
            }));
        }
        lines.clear();
    };

    for line in markdown.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            let heading = rest.split_whitespace().next().unwrap_or("").trim();
            if !heading.is_empty() {
                flush(&mut entries, current_tag.take(), &mut current_lines);
                let normalized = if heading.starts_with('v') || heading.starts_with('V') {
                    heading.to_string()
                } else {
                    format!("v{heading}")
                };
                current_tag = Some(normalized);
                continue;
            }
        }
        if current_tag.is_some() {
            current_lines.push(line);
        }
    }
    flush(&mut entries, current_tag, &mut current_lines);
    entries
}

pub async fn changelog_history() -> ApiResult<Json<Value>> {
    let mut releases = parse_changelog_entries(CHANGELOG_1_0);
    releases.extend(parse_changelog_entries(CHANGELOG_0_1));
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
