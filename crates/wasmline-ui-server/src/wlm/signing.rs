use serde_json::{json, Value};
use thiserror::Error;
use wasmline_ui_core::manifest::{public_key_hex, sign_manifest};
use wasmline_ui_proto::WasmlineManifest;

use crate::build::{self, SignManifestRequest};
use crate::{db, storage, state::AppState};
use super::inspect_wlm_bytes;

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
    fn from(error: serde_json::Error) -> Self { Self::Invalid(error.to_string()) }
}

impl From<sqlx::Error> for SignBuildError {
    fn from(error: sqlx::Error) -> Self { Self::Internal(error.into()) }
}

pub async fn sign_build_manifest(state: &AppState, request: SignManifestRequest) -> Result<Value, SignBuildError> {
    let signing_key = state.config.signing_key.as_deref().ok_or_else(|| SignBuildError::Invalid(
        "signing key is not configured (set WASMLINE_UI_SIGNING_KEY or --signing-key)".into()
    ))?;
    let job = db::jobs::get(&state.pool, &request.build_id).await?
        .ok_or_else(|| SignBuildError::NotFound("build job not found".into()))?;
    let record_value = job.record.ok_or_else(|| SignBuildError::Invalid("build job did not produce a build record".into()))?;
    let record: build::BuildRecord = serde_json::from_value(record_value)?;
    let manifest = WasmlineManifest {
        plugin_id: request.plugin_id.clone(), version: request.version.clone(), version_code: request.version_code.unwrap_or(1),
        display_name: request.display_name.clone(), author: request.author.clone(), description: request.description.clone(),
        icon_url: request.icon_url.clone(), home_page_url: request.home_page_url.clone(),
        build_timestamp: request.build_timestamp.unwrap_or_else(|| chrono::Utc::now().timestamp_millis()),
        metadata: request.metadata.clone().unwrap_or_default(),
        runtime_contract: Some(build::runtime_contract_to_proto(&record.runtime_contract)
            .map_err(|error| SignBuildError::Invalid(error.to_string()))?),
        aot_compatibility_profiles: record.resolved_profiles.iter().map(build::profile_to_proto).collect(),
        artifact_targets: record.artifact_targets.iter().map(|target| target.to_proto()).collect(),
    };
    let bytes = sign_manifest(&manifest, signing_key, request.public_key_id.as_deref())
        .map_err(|error| SignBuildError::Invalid(error.to_string()))?;
    let sha256 = storage::sha256_bytes(&bytes);
    let destination = storage::package_path(&state.config, &sha256)?;
    // Atomically replace the same package path, preserving the previous overwrite
    // behavior while avoiding a partially written manifest being downloaded.
    storage::write_content(&destination, &bytes, true)?;
    let public_key = public_key_hex(signing_key).map_err(|error| SignBuildError::Invalid(error.to_string()))?;
    let report = inspect_wlm_bytes(state, &bytes);
    db::packages::store(&state.pool, &db::packages::Package {
        sha256: sha256.clone(), size_bytes: bytes.len() as i64,
        plugin_id: Some(request.plugin_id.clone()), version: Some(request.version.clone()),
        report_json: serde_json::to_string(&report)?, relative_path: format!("packages/{sha256}.wlm"),
        created_at: db::now_rfc3339(),
    }).await?;
    Ok(json!({
        "sha256": sha256, "sizeBytes": bytes.len(), "pluginId": request.plugin_id, "version": request.version,
        "publicKeyHex": public_key, "publicKeyId": request.public_key_id,
        "downloadUrl": format!("/api/wlm/packages/{sha256}/download"), "report": report,
    }))
}
