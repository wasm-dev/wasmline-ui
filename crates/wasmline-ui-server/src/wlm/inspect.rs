use std::collections::BTreeSet;

use prost::Message;
use serde_json::{json, Value};
use wasmline_ui_core::manifest::{
    decode_envelope, decode_signed_manifest, inspect_signature, target_format_name, target_label,
    validate_envelope,
};

use crate::state::AppState;

/// Collects deduplicated trusted Ed25519 public keys from CLI config, SQLite `trusted_keys`,
/// and any ad-hoc keys supplied on an inspect request.
pub async fn collect_trusted_keys(state: &AppState, extra: &[String]) -> Vec<String> {
    let mut keys = Vec::new();
    let mut seen = BTreeSet::new();
    let push_key = |raw: &str, keys: &mut Vec<String>, seen: &mut BTreeSet<String>| {
        let trimmed = raw.trim().to_ascii_lowercase();
        if !trimmed.is_empty() && seen.insert(trimmed.clone()) {
            keys.push(trimmed);
        }
    };
    for key in &state.config.trusted_public_keys {
        push_key(key, &mut keys, &mut seen);
    }
    if let Ok(db_keys) = crate::db::keys::list(&state.pool).await {
        for item in db_keys {
            push_key(&item.public_key_hex, &mut keys, &mut seen);
        }
    }
    for key in extra {
        push_key(key, &mut keys, &mut seen);
    }
    keys
}

pub fn inspect_wlm_bytes(state: &AppState, bytes: &[u8]) -> Value {
    inspect_wlm_bytes_with_trusted(state, bytes, &state.config.trusted_public_keys)
}

pub fn inspect_wlm_bytes_with_trusted(
    state: &AppState,
    bytes: &[u8],
    trusted_public_keys: &[String],
) -> Value {
    let sha256 = crate::storage::sha256_bytes(bytes);
    let size_bytes = bytes.len();
    let envelope = match decode_envelope(bytes) {
        Ok(envelope) => envelope,
        Err(error) => {
            return json!({
                "valid": false,
                "sha256": sha256,
                "sizeBytes": size_bytes,
                "error": error.to_string(),
                "signature": null,
                "manifest": null,
                "targets": [],
                "profiles": [],
                "compatibility": { "knownProfileIds": [], "unknownProfileIds": [] },
                "sizeComposition": null,
            });
        }
    };
    let envelope_error = validate_envelope(&envelope).err().map(|error| error.to_string());
    let signature = inspect_signature(&envelope, trusted_public_keys);
    let signature_json = serde_json::to_value(&signature).unwrap_or(Value::Null);

    match decode_signed_manifest(bytes) {
        Ok((_envelope, manifest)) => {
            let known_ids = state
                .lock
                .profiles
                .iter()
                .map(|profile| profile.id.clone())
                .collect::<BTreeSet<_>>();
            let manifest_profile_ids = manifest
                .aot_compatibility_profiles
                .iter()
                .map(|profile| profile.id.clone())
                .collect::<BTreeSet<_>>();
            let known_profile_ids = manifest_profile_ids
                .intersection(&known_ids)
                .cloned()
                .collect::<Vec<_>>();
            let unknown_profile_ids = manifest_profile_ids
                .difference(&known_ids)
                .cloned()
                .collect::<Vec<_>>();

            let profiles = manifest
                .aot_compatibility_profiles
                .iter()
                .map(|profile| {
                    let backend = wasmline_ui_proto::EngineKind::try_from(profile.artifact_backend)
                        .map(|kind| kind.as_str().to_string())
                        .unwrap_or_else(|_| format!("UNKNOWN({})", profile.artifact_backend));
                    json!({
                        "id": profile.id,
                        "artifactBackend": backend,
                        "wasmtimeVersion": profile.wasmtime_version,
                        "wasmtimeDistributionVersion": profile.wasmtime_distribution_version,
                        "compileProfileSchemaVersion": profile.compile_profile_schema_version,
                        "known": known_ids.contains(&profile.id),
                    })
                })
                .collect::<Vec<_>>();

            let mut unique_artifacts = std::collections::BTreeMap::<String, i64>::new();
            let targets = manifest
                .artifact_targets
                .iter()
                .map(|target| {
                    let variants = target
                        .variants
                        .iter()
                        .map(|variant| {
                            unique_artifacts.insert(variant.sha256.clone(), variant.size_bytes);
                            let compatible = variant
                                .aot_compatibility_profile_ids
                                .iter()
                                .all(|profile_id| known_ids.contains(profile_id));
                            json!({
                                "aotCompatibilityProfileIds": variant.aot_compatibility_profile_ids,
                                "sha256": variant.sha256,
                                "sizeBytes": variant.size_bytes,
                                "compatible": compatible,
                            })
                        })
                        .collect::<Vec<_>>();
                    json!({
                        "format": target_format_name(target.format),
                        "operatingSystem": target.operating_system,
                        "architecture": target.architecture,
                        "pointerWidth": target.pointer_width,
                        "cpuFeatureProfile": target.cpu_feature_profile,
                        "label": target_label(target),
                        "variants": variants,
                    })
                })
                .collect::<Vec<_>>();
            let total_artifact_bytes: i64 = unique_artifacts.values().sum();
            let envelope_bytes = envelope.encode_to_vec().len() as i64;
            let payload_bytes = envelope.payload.len() as i64;
            let signature_bytes = envelope.signature.len() as i64;
            let other_bytes = (envelope_bytes - payload_bytes - signature_bytes).max(0);

            json!({
                "valid": envelope_error.is_none(),
                "validationError": envelope_error,
                "sha256": sha256,
                "sizeBytes": size_bytes,
                "signature": signature_json,
                "manifest": serde_json::to_value(&manifest).unwrap_or(Value::Null),
                "runtimeContract": manifest.runtime_contract.as_ref().map(|contract| json!({
                    "executionModel": contract.execution_model,
                    "invocationProtocol": contract.invocation_protocol,
                    "exportName": contract.export_name,
                    "contractMetadata": contract.contract_metadata,
                    "rawAbi": contract.raw_abi,
                })),
                "profiles": profiles,
                "targets": targets,
                "compatibility": {
                    "knownProfileIds": known_profile_ids,
                    "unknownProfileIds": unknown_profile_ids,
                },
                "sizeComposition": {
                    "envelopeBytes": envelope_bytes,
                    "payloadBytes": payload_bytes,
                    "signatureBytes": signature_bytes,
                    "artifactBytes": total_artifact_bytes,
                    "otherBytes": other_bytes,
                    "artifactCount": unique_artifacts.len(),
                    "artifacts": unique_artifacts.into_iter().map(|(sha256, size)| json!({ "sha256": sha256, "sizeBytes": size })).collect::<Vec<_>>(),
                },
                "signatureAlgorithm": envelope.algorithm,
                "formatVersion": envelope.format_version,
            })
        }
        Err(error) => {
            let envelope_bytes = envelope.encode_to_vec().len();
            json!({
                "valid": false,
                "error": error.to_string(),
                "sha256": sha256,
                "sizeBytes": size_bytes,
                "signature": signature_json,
                "manifest": null,
                "targets": [],
                "profiles": [],
                "compatibility": { "knownProfileIds": [], "unknownProfileIds": [] },
                "sizeComposition": {
                    "envelopeBytes": envelope_bytes,
                    "payloadBytes": envelope.payload.len(),
                    "signatureBytes": envelope.signature.len(),
                    "artifactBytes": 0,
                    "otherBytes": 0,
                    "artifactCount": 0,
                    "artifacts": [],
                },
            })
        }
    }
}
