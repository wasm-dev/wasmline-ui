use wasmline_ui_proto::{SignedManifestEnvelope, WasmlineManifest};

use super::canonical::target_sort_key;
use super::{ManifestError, CURRENT_FORMAT_VERSION, MAX_PAYLOAD_BYTES, SIGNATURE_ALGORITHM, SIGNATURE_SIZE_BYTES};

/// Validates envelope and manifest fields before signature verification or display.
pub fn validate_envelope(envelope: &SignedManifestEnvelope) -> Result<(), ManifestError> {
    if envelope.format_version != 1 && envelope.format_version != CURRENT_FORMAT_VERSION {
        return Err(ManifestError::validation(format!(
            "Unsupported manifest format version {}.",
            envelope.format_version
        )));
    }
    if envelope.algorithm != SIGNATURE_ALGORITHM {
        return Err(ManifestError::validation(format!(
            "Manifest signature algorithm must be {SIGNATURE_ALGORITHM}."
        )));
    }
    if envelope.signature.len() != SIGNATURE_SIZE_BYTES {
        return Err(ManifestError::validation(format!(
            "Manifest Ed25519 signature must contain {SIGNATURE_SIZE_BYTES} bytes."
        )));
    }
    if envelope.payload.is_empty() {
        return Err(ManifestError::validation("Manifest payload must not be empty."));
    }
    if envelope.payload.len() > MAX_PAYLOAD_BYTES {
        return Err(ManifestError::validation(format!(
            "Manifest payload exceeds the configured {MAX_PAYLOAD_BYTES}-byte limit."
        )));
    }
    Ok(())
}

fn string_error(field: &str, value: &str, allow_empty: bool) -> Result<(), ManifestError> {
    if !allow_empty && value.trim().is_empty() {
        return Err(ManifestError::validation(format!("{field} must not be blank.")));
    }
    if value.len() > 16 * 1024 {
        return Err(ManifestError::validation(format!(
            "{field} exceeds the configured 16384-byte string limit."
        )));
    }
    Ok(())
}

pub fn validate_manifest(manifest: &WasmlineManifest) -> Result<(), ManifestError> {
    string_error("pluginId", &manifest.plugin_id, false)?;
    string_error("version", &manifest.version, false)?;
    if manifest.version_code < 0 {
        return Err(ManifestError::validation("Manifest versionCode must be non-negative."));
    }
    if manifest.build_timestamp < 0 {
        return Err(ManifestError::validation("Manifest buildTimestamp must be non-negative."));
    }
    for (key, value) in &manifest.metadata {
        string_error("metadata key", key, false)?;
        string_error(&format!("metadata[{key}]"), value, true)?;
    }
    let contract = manifest
        .runtime_contract
        .as_ref()
        .ok_or_else(|| ManifestError::validation("Manifest runtimeContract must be present."))?;
    if let Some(export_name) = &contract.export_name {
        string_error("runtimeContract.exportName", export_name, false)?;
    }
    for (key, value) in &contract.contract_metadata {
        string_error("contractMetadata key", key, false)?;
        string_error(&format!("contractMetadata[{key}]"), value, true)?;
    }
    if manifest.artifact_targets.is_empty() {
        return Err(ManifestError::validation(
            "Manifest must contain at least one artifact target.",
        ));
    }
    let profile_ids = manifest
        .aot_compatibility_profiles
        .iter()
        .map(|profile| profile.id.clone())
        .collect::<std::collections::BTreeSet<_>>();
    if profile_ids.len() != manifest.aot_compatibility_profiles.len() {
        return Err(ManifestError::validation("Manifest contains duplicate AOT profiles."));
    }
    for profile in &manifest.aot_compatibility_profiles {
        let digest = profile.id.strip_prefix("sha256:").unwrap_or("");
        if digest.len() != 64 || !digest.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) {
            return Err(ManifestError::validation(format!(
                "AOT compatibility profile ID '{}' must use sha256:<lowercase-digest>.",
                profile.id
            )));
        }
    }
    let mut target_keys = std::collections::BTreeSet::new();
    for target in &manifest.artifact_targets {
        if !target_keys.insert(target_sort_key(target)) {
            return Err(ManifestError::validation("Manifest contains duplicate artifact targets."));
        }
        if target.variants.is_empty() {
            return Err(ManifestError::validation("Artifact target must contain a variant."));
        }
        for variant in &target.variants {
            if variant.sha256.len() != 64
                || !variant
                    .sha256
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            {
                return Err(ManifestError::validation(format!(
                    "Artifact variant SHA-256 '{}' must contain 64 lowercase hexadecimal characters.",
                    variant.sha256
                )));
            }
            if variant.size_bytes <= 0 {
                return Err(ManifestError::validation("Artifact variant sizeBytes must be positive."));
            }
            for profile_id in &variant.aot_compatibility_profile_ids {
                if !profile_ids.contains(profile_id) {
                    return Err(ManifestError::validation(format!(
                        "Artifact variant references unknown profile '{profile_id}'."
                    )));
                }
            }
        }
    }
    Ok(())
}
