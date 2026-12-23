use std::collections::{BTreeMap, BTreeSet};

use axum::body::Bytes;
use axum::extract::{Multipart, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use wasmline_ui_core::diff::{diff_wasm_analyses, ByteDelta};
use wasmline_ui_core::wasm::{analyze_wasm, WasmAnalysis};

use super::error::{ApiError, ApiResult};
use crate::build::BuildRecord;
use crate::state::AppState;
use crate::{db, wlm};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffWasmJsonRequest {
    pub left_sha256: String,
    pub right_sha256: String,
}

async fn load_analysis(state: &AppState, sha256: &str) -> ApiResult<WasmAnalysis> {
    let stored = db::analyses::get(&state.pool, sha256)
        .await?
        .ok_or_else(|| ApiError::not_found(format!("analysis not found for {sha256}")))?;
    Ok(serde_json::from_str(&stored.wasm_json)?)
}

pub async fn diff_wasm(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if content_type.starts_with("application/json") || content_type.is_empty() {
        let req: DiffWasmJsonRequest = serde_json::from_slice(&body)?;
        let left = load_analysis(&state, req.left_sha256.trim()).await?;
        let right = load_analysis(&state, req.right_sha256.trim()).await?;
        let report = diff_wasm_analyses(&left, &right);
        return Ok(Json(serde_json::to_value(report)?));
    }
    Err(ApiError::bad_request(
        "send JSON { leftSha256, rightSha256 } to /api/diff/wasm or multipart files to /api/diff/wasm/upload",
    ))
}

pub async fn diff_wasm_upload(
    State(_state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut left_bytes: Option<Vec<u8>> = None;
    let mut right_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        let bytes = field
            .bytes()
            .await
            .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
        if name == "left" {
            left_bytes = Some(bytes.to_vec());
        } else if name == "right" {
            right_bytes = Some(bytes.to_vec());
        }
    }
    let left_bytes = left_bytes
        .ok_or_else(|| ApiError::bad_request("multipart field 'left' (.wasm) is required"))?;
    let right_bytes = right_bytes
        .ok_or_else(|| ApiError::bad_request("multipart field 'right' (.wasm) is required"))?;

    let report = tokio::task::spawn_blocking(move || {
        let left = analyze_wasm(&left_bytes).map_err(|e| e.to_string())?;
        let right = analyze_wasm(&right_bytes).map_err(|e| e.to_string())?;
        Ok::<_, String>(diff_wasm_analyses(&left, &right))
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::bad_request)?;
    Ok(Json(serde_json::to_value(report)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffBuildsRequest {
    pub left_job_id: String,
    pub right_job_id: String,
}

pub async fn diff_builds(
    State(state): State<AppState>,
    Json(req): Json<DiffBuildsRequest>,
) -> ApiResult<Json<Value>> {
    let left_job = db::jobs::get(&state.pool, req.left_job_id.trim())
        .await?
        .ok_or_else(|| ApiError::not_found("left build job not found"))?;
    let right_job = db::jobs::get(&state.pool, req.right_job_id.trim())
        .await?
        .ok_or_else(|| ApiError::not_found("right build job not found"))?;

    let left_rec: Option<BuildRecord> = left_job
        .record
        .clone()
        .and_then(|v| serde_json::from_value(v).ok());
    let right_rec: Option<BuildRecord> = right_job
        .record
        .clone()
        .and_then(|v| serde_json::from_value(v).ok());

    let mut left_map: BTreeMap<String, (String, u64)> = BTreeMap::new();
    let mut right_map: BTreeMap<String, (String, u64)> = BTreeMap::new();
    let mut left_total = 0u64;
    let mut right_total = 0u64;

    if let Some(ref rec) = left_rec {
        for out in &rec.compiled_outputs {
            let key = format!(
                "{} / {} / {}",
                out.format.as_str(),
                out.normalized_target,
                out.artifact_backend
                    .map(|b| b.as_str())
                    .unwrap_or("RAW")
            );
            left_total += out.size_bytes;
            left_map.insert(key, (out.sha256.clone(), out.size_bytes));
        }
    }
    if let Some(ref rec) = right_rec {
        for out in &rec.compiled_outputs {
            let key = format!(
                "{} / {} / {}",
                out.format.as_str(),
                out.normalized_target,
                out.artifact_backend
                    .map(|b| b.as_str())
                    .unwrap_or("RAW")
            );
            right_total += out.size_bytes;
            right_map.insert(key, (out.sha256.clone(), out.size_bytes));
        }
    }

    let keys: BTreeSet<String> = left_map.keys().chain(right_map.keys()).cloned().collect();
    let outputs: Vec<Value> = keys
        .into_iter()
        .map(|key| {
            let l = left_map.get(&key);
            let r = right_map.get(&key);
            let left_bytes = l.map(|(_, s)| *s).unwrap_or(0);
            let right_bytes = r.map(|(_, s)| *s).unwrap_or(0);
            let status = match (l, r) {
                (None, Some(_)) => "added",
                (Some(_), None) => "removed",
                (Some((ls, _)), Some((rs, _))) if ls == rs => "identical",
                (Some((_, lb)), Some((_, rb))) if rb > lb => "grown",
                (Some((_, lb)), Some((_, rb))) if rb < lb => "shrunk",
                _ => "changed",
            };
            json!({
                "key": key,
                "status": status,
                "leftSha256": l.map(|(s, _)| s.as_str()),
                "rightSha256": r.map(|(s, _)| s.as_str()),
                "leftBytes": left_bytes,
                "rightBytes": right_bytes,
                "deltaBytes": right_bytes as i64 - left_bytes as i64,
            })
        })
        .collect();

    Ok(Json(json!({
        "left": {
            "id": left_job.id,
            "inputName": left_job.input_name,
            "inputSha256": left_job.input_sha256,
            "inputSize": left_job.input_size,
            "status": left_job.status,
            "createdAt": left_job.created_at,
        },
        "right": {
            "id": right_job.id,
            "inputName": right_job.input_name,
            "inputSha256": right_job.input_sha256,
            "inputSize": right_job.input_size,
            "status": right_job.status,
            "createdAt": right_job.created_at,
        },
        "inputSize": ByteDelta::from_pair(left_job.input_size.max(0) as u64, right_job.input_size.max(0) as u64),
        "totalOutputSize": ByteDelta::from_pair(left_total, right_total),
        "outputs": outputs,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffManifestsRequest {
    pub left_sha256: String,
    pub right_sha256: String,
}

fn compare_manifest_reports(left: &Value, right: &Value) -> Value {
    let left_manifest = left.get("manifest").unwrap_or(&Value::Null);
    let right_manifest = right.get("manifest").unwrap_or(&Value::Null);

    let field_diff = |field: &str| {
        let l = left_manifest.get(field).cloned().unwrap_or(Value::Null);
        let r = right_manifest.get(field).cloned().unwrap_or(Value::Null);
        json!({ "field": field, "left": l, "right": r, "changed": l != r })
    };

    let metadata_changes = [
        "pluginId",
        "version",
        "versionCode",
        "displayName",
        "author",
        "description",
    ]
    .into_iter()
    .map(field_diff)
    .collect::<Vec<_>>();

    let extract_profiles = |v: &Value| -> BTreeSet<String> {
        v.get("profiles")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| p.get("id").and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let left_profiles = extract_profiles(left);
    let right_profiles = extract_profiles(right);

    let extract_targets = |v: &Value| -> BTreeMap<String, u64> {
        let mut map = BTreeMap::new();
        if let Some(arr) = v.get("targets").and_then(Value::as_array) {
            for target in arr {
                let label = target
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("target")
                    .to_string();
                let bytes: u64 = target
                    .get("variants")
                    .and_then(Value::as_array)
                    .map(|vars| {
                        vars.iter()
                            .filter_map(|var| var.get("sizeBytes").and_then(Value::as_u64))
                            .sum()
                    })
                    .unwrap_or(0);
                map.insert(label, bytes);
            }
        }
        map
    };
    let left_targets = extract_targets(left);
    let right_targets = extract_targets(right);
    let all_targets: BTreeSet<String> = left_targets
        .keys()
        .chain(right_targets.keys())
        .cloned()
        .collect();
    let target_deltas: Vec<Value> = all_targets
        .into_iter()
        .map(|label| {
            let l = left_targets.get(&label).copied().unwrap_or(0);
            let r = right_targets.get(&label).copied().unwrap_or(0);
            json!({
                "label": label,
                "leftBytes": l,
                "rightBytes": r,
                "deltaBytes": r as i64 - l as i64,
            })
        })
        .collect();

    let left_size = left.get("sizeBytes").and_then(Value::as_u64).unwrap_or(0);
    let right_size = right.get("sizeBytes").and_then(Value::as_u64).unwrap_or(0);
    let left_art = left
        .get("sizeComposition")
        .and_then(|s| s.get("artifactBytes"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let right_art = right
        .get("sizeComposition")
        .and_then(|s| s.get("artifactBytes"))
        .and_then(Value::as_u64)
        .unwrap_or(0);

    json!({
        "leftSha256": left.get("sha256"),
        "rightSha256": right.get("sha256"),
        "manifestSize": ByteDelta::from_pair(left_size, right_size),
        "artifactSize": ByteDelta::from_pair(left_art, right_art),
        "metadata": metadata_changes,
        "profiles": {
            "added": right_profiles.difference(&left_profiles).cloned().collect::<Vec<_>>(),
            "removed": left_profiles.difference(&right_profiles).cloned().collect::<Vec<_>>(),
        },
        "targets": target_deltas,
        "leftSignature": left.get("signature"),
        "rightSignature": right.get("signature"),
    })
}

pub async fn diff_manifests(
    State(state): State<AppState>,
    Json(req): Json<DiffManifestsRequest>,
) -> ApiResult<Json<Value>> {
    let left_pkg = db::packages::get(&state.pool, req.left_sha256.trim())
        .await?
        .ok_or_else(|| ApiError::not_found("left package not found"))?;
    let right_pkg = db::packages::get(&state.pool, req.right_sha256.trim())
        .await?
        .ok_or_else(|| ApiError::not_found("right package not found"))?;
    let left_report: Value = serde_json::from_str(&left_pkg.report_json)?;
    let right_report: Value = serde_json::from_str(&right_pkg.report_json)?;
    Ok(Json(compare_manifest_reports(&left_report, &right_report)))
}

pub async fn diff_manifests_upload(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut left_bytes: Option<Vec<u8>> = None;
    let mut right_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        let bytes = field
            .bytes()
            .await
            .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
        if name == "left" {
            left_bytes = Some(bytes.to_vec());
        } else if name == "right" {
            right_bytes = Some(bytes.to_vec());
        }
    }
    let left_bytes = left_bytes
        .ok_or_else(|| ApiError::bad_request("multipart field 'left' (.wlm) is required"))?;
    let right_bytes = right_bytes
        .ok_or_else(|| ApiError::bad_request("multipart field 'right' (.wlm) is required"))?;

    let trusted = wlm::collect_trusted_keys(&state, &[]).await;
    let left_report = wlm::inspect_wlm_bytes_with_trusted(&state, &left_bytes, &trusted);
    let right_report = wlm::inspect_wlm_bytes_with_trusted(&state, &right_bytes, &trusted);
    Ok(Json(compare_manifest_reports(&left_report, &right_report)))
}
