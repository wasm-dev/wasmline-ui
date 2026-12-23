use serde_json::{json, Value};
use thiserror::Error;
use wasmline_ui_core::manifest::{
    canonicalize_manifest, encode_manifest_canonical, public_key_hex, sign_manifest,
    validate_manifest,
};
use wasmline_ui_core::wasm::{analyze_wasm, build_raw_abi_metadata, WasmAnalysis};
use wasmline_ui_proto::WasmlineManifest;

use super::{collect_trusted_keys, inspect_wlm_bytes_with_trusted};
use crate::build::{self, SignManifestRequest};
use crate::state::AppState;
use crate::{db, storage};

#[derive(Debug, Error)]
pub enum SignBuildError {
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0:#}")]
    Internal(#[from] anyhow::Error),
}

impl From<serde_json::Error> for SignBuildError {
    fn from(error: serde_json::Error) -> Self {
        Self::Invalid(error.to_string())
    }
}

impl From<sqlx::Error> for SignBuildError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.into())
    }
}

async fn resolve_raw_abi(
    state: &AppState,
    job_id: &str,
    input_sha256: &str,
    record: &build::BuildRecord,
) -> Option<wasmline_ui_proto::RawAbiMetadata> {
    if record.runtime_contract.execution_model != "CORE_WASM"
        || record.runtime_contract.invocation_protocol != "RAW_EXPORT"
    {
        return None;
    }
    if let Ok(Some(stored)) = db::analyses::get(&state.pool, input_sha256).await {
        if let Ok(analysis) = serde_json::from_str::<WasmAnalysis>(&stored.wasm_json) {
            return Some(build_raw_abi_metadata(&analysis));
        }
    }
    if let Ok(path) = storage::job_input_path(&state.config, job_id) {
        if let Ok(bytes) = std::fs::read(&path) {
            if let Ok(analysis) = analyze_wasm(&bytes) {
                return Some(build_raw_abi_metadata(&analysis));
            }
        }
    }
    None
}

async fn build_manifest_from_request(
    state: &AppState,
    request: &SignManifestRequest,
) -> Result<WasmlineManifest, SignBuildError> {
    let job = db::jobs::get(&state.pool, &request.build_id)
        .await?
        .ok_or_else(|| SignBuildError::NotFound("build job not found".into()))?;
    let record_value = job
        .record
        .ok_or_else(|| SignBuildError::Invalid("build job did not produce a build record".into()))?;
    let record: build::BuildRecord = serde_json::from_value(record_value)?;
    let raw_abi = resolve_raw_abi(state, &job.id, &job.input_sha256, &record).await;
    let runtime_contract = build::runtime_contract_to_proto_with_raw_abi(&record.runtime_contract, raw_abi)
        .map_err(|error| SignBuildError::Invalid(error.to_string()))?;
    Ok(WasmlineManifest {
        plugin_id: request.plugin_id.clone(),
        version: request.version.clone(),
        version_code: request.version_code.unwrap_or(1),
        display_name: request.display_name.clone(),
        author: request.author.clone(),
        description: request.description.clone(),
        icon_url: request.icon_url.clone(),
        home_page_url: request.home_page_url.clone(),
        build_timestamp: request
            .build_timestamp
            .unwrap_or_else(|| chrono::Utc::now().timestamp_millis()),
        metadata: request.metadata.clone().unwrap_or_default(),
        runtime_contract: Some(runtime_contract),
        aot_compatibility_profiles: record
            .resolved_profiles
            .iter()
            .map(build::profile_to_proto)
            .collect(),
        artifact_targets: record
            .artifact_targets
            .iter()
            .map(|target| target.to_proto())
            .collect(),
    })
}

/// Builds, canonicalizes, and validates a manifest dry-run preview without requiring a signing key.
pub async fn preview_build_manifest(
    state: &AppState,
    request: SignManifestRequest,
) -> Result<Value, SignBuildError> {
    let manifest = canonicalize_manifest(build_manifest_from_request(state, &request).await?);
    let validation_error = validate_manifest(&manifest).err().map(|e| e.to_string());
    let payload = encode_manifest_canonical(&manifest);
    Ok(json!({
        "valid": validation_error.is_none(),
        "validationError": validation_error,
        "payloadBytes": payload.len(),
        "payloadSha256": storage::sha256_bytes(&payload),
        "profileCount": manifest.aot_compatibility_profiles.len(),
        "targetCount": manifest.artifact_targets.len(),
        "hasRawAbi": manifest.runtime_contract.as_ref().and_then(|c| c.raw_abi.as_ref()).is_some(),
        "manifest": serde_json::to_value(&manifest).unwrap_or(Value::Null),
    }))
}

pub async fn sign_build_manifest(
    state: &AppState,
    request: SignManifestRequest,
) -> Result<Value, SignBuildError> {
    let signing_key = state.config.signing_key.as_deref().ok_or_else(|| {
        SignBuildError::Invalid(
            "signing key is not configured (set WASMLINE_UI_SIGNING_KEY or --signing-key)".into(),
        )
    })?;
    let manifest = build_manifest_from_request(state, &request).await?;
    let bytes = sign_manifest(&manifest, signing_key, request.public_key_id.as_deref())
        .map_err(|error| SignBuildError::Invalid(error.to_string()))?;
    let sha256 = storage::sha256_bytes(&bytes);
    let destination = storage::package_path(&state.config, &sha256)?;
    // Atomically replace the same package path, preserving the previous overwrite
    // behavior while avoiding a partially written manifest being downloaded.
    storage::write_content(&destination, &bytes, true)?;
    let public_key =
        public_key_hex(signing_key).map_err(|error| SignBuildError::Invalid(error.to_string()))?;
    let trusted_keys = collect_trusted_keys(state, std::slice::from_ref(&public_key)).await;
    let report = inspect_wlm_bytes_with_trusted(state, &bytes, &trusted_keys);
    db::packages::store(
        &state.pool,
        &db::packages::Package {
            sha256: sha256.clone(),
            size_bytes: bytes.len() as i64,
            plugin_id: Some(request.plugin_id.clone()),
            version: Some(request.version.clone()),
            report_json: serde_json::to_string(&report)?,
            relative_path: format!("packages/{sha256}.wlm"),
            created_at: db::now_rfc3339(),
        },
    )
    .await?;
    crate::webhooks::dispatch_event(
        state,
        "manifest.signed",
        json!({
            "sha256": sha256,
            "pluginId": request.plugin_id,
            "version": request.version,
            "buildId": request.build_id,
            "sizeBytes": bytes.len(),
        }),
    );
    Ok(json!({
        "sha256": sha256,
        "sizeBytes": bytes.len(),
        "pluginId": request.plugin_id,
        "version": request.version,
        "publicKeyHex": public_key,
        "publicKeyId": request.public_key_id,
        "downloadUrl": format!("/api/wlm/packages/{sha256}/download"),
        "bundleUrl": format!("/api/wlm/packages/{sha256}/bundle"),
        "report": report,
    }))
}
