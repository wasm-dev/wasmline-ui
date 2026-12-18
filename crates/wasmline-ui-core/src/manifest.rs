use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use prost::Message;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use wasmline_ui_proto::{
    ArtifactFormat, ArtifactTarget, ArtifactVariant, RuntimeContract, SignedManifestEnvelope,
    WasmlineManifest,
};

pub const CURRENT_FORMAT_VERSION: i32 = 2;
pub const SIGNATURE_ALGORITHM: &str = "Ed25519";
pub const SIGNATURE_SIZE_BYTES: usize = 64;
pub const SIGNING_DOMAIN: &[u8] = b"wasmline.manifest\0";
pub const MAX_MANIFEST_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PAYLOAD_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("invalid manifest protobuf: {0}")]
    Decode(#[from] prost::DecodeError),
    #[error("{0}")]
    Validation(String),
    #[error("invalid signing key: {0}")]
    Key(String),
    #[error("invalid signature: {0}")]
    Signature(String),
}

impl ManifestError {
    fn validation(message: impl Into<String>) -> Self {
        ManifestError::Validation(message.into())
    }
}

/// Builds the exact domain-separated Ed25519 signing input.
pub fn signing_message(format_version: i32, public_key_id: Option<&str>, payload: &[u8]) -> Vec<u8> {
    let version = format_version.to_be_bytes();
    if format_version == 1 {
        let mut output = Vec::with_capacity(SIGNING_DOMAIN.len() + 4 + payload.len());
        output.extend_from_slice(SIGNING_DOMAIN);
        output.extend_from_slice(&version);
        output.extend_from_slice(payload);
        return output;
    }
    let key_id = public_key_id.unwrap_or("").as_bytes();
    let mut output = Vec::with_capacity(SIGNING_DOMAIN.len() + 8 + key_id.len() + payload.len());
    output.extend_from_slice(SIGNING_DOMAIN);
    output.extend_from_slice(&version);
    output.extend_from_slice(&(key_id.len() as u32).to_be_bytes());
    output.extend_from_slice(key_id);
    output.extend_from_slice(payload);
    output
}

/// Returns a deterministically ordered manifest without changing domain values.
pub fn canonicalize_manifest(mut manifest: WasmlineManifest) -> WasmlineManifest {
    if let Some(contract) = manifest.runtime_contract.as_mut() {
        canonicalize_contract(contract);
    }
    manifest.aot_compatibility_profiles.sort_by(|a, b| a.id.cmp(&b.id));
    for target in manifest.artifact_targets.iter_mut() {
        let mut merged: BTreeMap<(String, i64), Vec<String>> = BTreeMap::new();
        for variant in target.variants.drain(..) {
            let entry = merged.entry((variant.sha256, variant.size_bytes)).or_default();
            entry.extend(variant.aot_compatibility_profile_ids);
            entry.sort();
            entry.dedup();
        }
        let mut variants = merged
            .into_iter()
            .map(|((sha256, size_bytes), profile_ids)| ArtifactVariant {
                aot_compatibility_profile_ids: profile_ids,
                sha256,
                size_bytes,
            })
            .collect::<Vec<_>>();
        variants.sort_by(|a, b| {
            (
                a.aot_compatibility_profile_ids.join("\0"),
                a.sha256.as_str(),
            )
                .cmp(&(
                    b.aot_compatibility_profile_ids.join("\0"),
                    b.sha256.as_str(),
                ))
        });
        target.variants = variants;
    }
    manifest.artifact_targets.sort_by_key(target_sort_key);
    manifest
}

fn canonicalize_contract(contract: &mut RuntimeContract) {
    if let Some(raw_abi) = contract.raw_abi.as_mut() {
        raw_abi.exports.sort_by(|a, b| (a.name.as_str(), a.kind).cmp(&(b.name.as_str(), b.kind)));
        raw_abi.imports.sort_by(|a, b| (a.module.as_str(), a.name.as_str()).cmp(&(b.module.as_str(), b.name.as_str())));
        raw_abi.required_features.sort();
        raw_abi.required_features.dedup();
    }
}

use std::collections::BTreeMap;

fn target_sort_key(target: &ArtifactTarget) -> (String, String, String, String, String) {
    (
        target_format_name(target.format).to_string(),
        target.operating_system.clone().unwrap_or_default(),
        target.architecture.clone().unwrap_or_default(),
        target.pointer_width.map(|v| v.to_string()).unwrap_or_default(),
        target.cpu_feature_profile.clone().unwrap_or_default(),
    )
}

pub fn target_key(target: &ArtifactTarget) -> String {
    let (_, os, arch, pointer, cpu) = target_sort_key(target);
    format!("{os}\0{arch}\0{pointer}\0{cpu}")
}

pub fn target_format_name(format: i32) -> &'static str {
    match ArtifactFormat::try_from(format).ok() {
        Some(ArtifactFormat::RawWasm) => "RAW_WASM",
        Some(ArtifactFormat::Cwasm) => "CWASM",
        Some(ArtifactFormat::Pwasm) => "PWASM",
        None => "UNKNOWN",
    }
}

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

pub fn decode_envelope(bytes: &[u8]) -> Result<SignedManifestEnvelope, ManifestError> {
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(ManifestError::validation(format!(
            "Signed manifest exceeds the {MAX_MANIFEST_BYTES}-byte limit."
        )));
    }
    let mut envelope = SignedManifestEnvelope::decode(bytes)?;
    // Kotlinx protobuf omits a field when its value equals the declared default.
    // Older manifests omit `algorithm: "Ed25519"`; restore the default before validation.
    if envelope.algorithm.trim().is_empty() {
        envelope.algorithm = SIGNATURE_ALGORITHM.to_string();
    }
    Ok(envelope)
}

pub fn decode_signed_manifest(bytes: &[u8]) -> Result<(SignedManifestEnvelope, WasmlineManifest), ManifestError> {
    let envelope = decode_envelope(bytes)?;
    validate_envelope(&envelope)?;
    let manifest = WasmlineManifest::decode(envelope.payload.as_slice())?;
    validate_manifest(&manifest)?;
    Ok((envelope, manifest))
}

pub fn parse_private_key(private_key_hex: &str) -> Result<SigningKey, ManifestError> {
    let trimmed = private_key_hex.trim();
    let bytes = hex::decode(trimmed).map_err(|error| ManifestError::Key(error.to_string()))?;
    let seed: [u8; 32] = match bytes.len() {
        32 => bytes.as_slice().try_into().unwrap(),
        64 => bytes[..32].try_into().unwrap(),
        other => {
            return Err(ManifestError::Key(format!(
                "expected 32-byte seed or 64-byte key pair hex, got {other} bytes"
            )))
        }
    };
    Ok(SigningKey::from_bytes(&seed))
}

fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(((value as u8) & 0x7f) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn write_tag(out: &mut Vec<u8>, field: u32, wire: u32) {
    write_varint(out, ((field << 3) | wire) as u64);
}

fn write_bytes(out: &mut Vec<u8>, field: u32, bytes: &[u8]) {
    write_tag(out, field, 2);
    write_varint(out, bytes.len() as u64);
    out.extend_from_slice(bytes);
}

fn write_string(out: &mut Vec<u8>, field: u32, value: &str) {
    write_bytes(out, field, value.as_bytes());
}

fn write_string_opt(out: &mut Vec<u8>, field: u32, value: Option<&str>) {
    if let Some(value) = value {
        write_string(out, field, value);
    }
}

fn write_enum(out: &mut Vec<u8>, field: u32, value: i32) {
    write_tag(out, field, 0);
    write_varint(out, value as i64 as u64);
}

fn write_int32(out: &mut Vec<u8>, field: u32, value: i32) {
    write_tag(out, field, 0);
    write_varint(out, value as i64 as u64);
}

fn write_int64(out: &mut Vec<u8>, field: u32, value: i64) {
    write_tag(out, field, 0);
    write_varint(out, value as u64);
}

fn write_int32_opt(out: &mut Vec<u8>, field: u32, value: Option<i32>) {
    if let Some(value) = value {
        write_int32(out, field, value);
    }
}

fn write_message(out: &mut Vec<u8>, field: u32, body: &[u8]) {
    write_bytes(out, field, body);
}

fn write_map(out: &mut Vec<u8>, field: u32, map: &std::collections::HashMap<String, String>) {
    let mut entries = map.iter().collect::<Vec<_>>();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    for (key, value) in entries {
        let mut entry = Vec::new();
        write_string(&mut entry, 1, key);
        write_string(&mut entry, 2, value);
        write_message(out, field, &entry);
    }
}

fn write_packed_enums(out: &mut Vec<u8>, field: u32, values: &[i32]) {
    if values.is_empty() {
        return;
    }
    let mut body = Vec::new();
    for value in values {
        write_varint(&mut body, *value as i64 as u64);
    }
    write_bytes(out, field, &body);
}

/// Encodes a canonical manifest payload with sorted maps and canonical nested ordering.
/// This matches the byte contract expected by the wasmline loader.
pub fn encode_manifest_canonical(manifest: &WasmlineManifest) -> Vec<u8> {
    let manifest = canonicalize_manifest(manifest.clone());
    let mut out = Vec::new();
    write_string(&mut out, 1, &manifest.plugin_id);
    write_string(&mut out, 2, &manifest.version);
    write_int64(&mut out, 3, manifest.version_code);
    write_string_opt(&mut out, 5, manifest.display_name.as_deref());
    write_string_opt(&mut out, 6, manifest.author.as_deref());
    write_string_opt(&mut out, 7, manifest.description.as_deref());
    write_string_opt(&mut out, 8, manifest.icon_url.as_deref());
    write_string_opt(&mut out, 9, manifest.home_page_url.as_deref());
    write_int64(&mut out, 10, manifest.build_timestamp);
    write_map(&mut out, 11, &manifest.metadata);
    if let Some(contract) = &manifest.runtime_contract {
        let mut body = Vec::new();
        write_enum(&mut body, 1, contract.execution_model);
        write_enum(&mut body, 2, contract.invocation_protocol);
        write_string_opt(&mut body, 3, contract.export_name.as_deref());
        write_map(&mut body, 4, &contract.contract_metadata);
        if let Some(raw_abi) = &contract.raw_abi {
            let mut abi = Vec::new();
            write_int32(&mut abi, 1, raw_abi.version);
            for export in &raw_abi.exports {
                let mut item = Vec::new();
                write_string(&mut item, 1, &export.name);
                write_enum(&mut item, 2, export.kind);
                if let Some(signature) = &export.signature {
                    let mut sig = Vec::new();
                    write_packed_enums(&mut sig, 1, &signature.parameters);
                    write_packed_enums(&mut sig, 2, &signature.results);
                    write_message(&mut item, 3, &sig);
                }
                write_message(&mut abi, 2, &item);
            }
            for import in &raw_abi.imports {
                let mut item = Vec::new();
                write_string(&mut item, 1, &import.module);
                write_string(&mut item, 2, &import.name);
                if let Some(signature) = &import.signature {
                    let mut sig = Vec::new();
                    write_packed_enums(&mut sig, 1, &signature.parameters);
                    write_packed_enums(&mut sig, 2, &signature.results);
                    write_message(&mut item, 3, &sig);
                }
                write_message(&mut abi, 3, &item);
            }
            write_string_opt(&mut abi, 4, raw_abi.memory_export.as_deref());
            write_packed_enums(&mut abi, 5, &raw_abi.required_features);
            write_message(&mut body, 5, &abi);
        }
        write_message(&mut out, 13, &body);
    }
    for profile in &manifest.aot_compatibility_profiles {
        let mut body = Vec::new();
        write_string(&mut body, 1, &profile.id);
        write_enum(&mut body, 2, profile.artifact_backend);
        write_string(&mut body, 3, &profile.wasmtime_version);
        write_string(&mut body, 4, &profile.wasmtime_distribution_version);
        write_int32(&mut body, 5, profile.compile_profile_schema_version);
        write_message(&mut out, 14, &body);
    }
    for target in &manifest.artifact_targets {
        let mut body = Vec::new();
        write_enum(&mut body, 1, target.format);
        write_string_opt(&mut body, 2, target.operating_system.as_deref());
        write_string_opt(&mut body, 3, target.architecture.as_deref());
        write_int32_opt(&mut body, 4, target.pointer_width);
        write_string_opt(&mut body, 5, target.cpu_feature_profile.as_deref());
        for variant in &target.variants {
            let mut item = Vec::new();
            for profile_id in &variant.aot_compatibility_profile_ids {
                write_string(&mut item, 1, profile_id);
            }
            write_string(&mut item, 2, &variant.sha256);
            write_int64(&mut item, 3, variant.size_bytes);
            write_message(&mut body, 6, &item);
        }
        write_message(&mut out, 15, &body);
    }
    out
}

pub fn sign_manifest(
    manifest: &WasmlineManifest,
    private_key_hex: &str,
    public_key_id: Option<&str>,
) -> Result<Vec<u8>, ManifestError> {
    let manifest = canonicalize_manifest(manifest.clone());
    validate_manifest(&manifest)?;
    let payload = encode_manifest_canonical(&manifest);
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(ManifestError::validation(format!(
            "Manifest payload is {} bytes; maximum is {MAX_PAYLOAD_BYTES} bytes.",
            payload.len()
        )));
    }
    let key = parse_private_key(private_key_hex)?;
    let message = signing_message(CURRENT_FORMAT_VERSION, public_key_id, &payload);
    let signature = key.sign(&message);
    let envelope = SignedManifestEnvelope {
        signature: signature.to_bytes().to_vec(),
        algorithm: SIGNATURE_ALGORITHM.into(),
        public_key_id: public_key_id.map(|value| value.to_string()),
        format_version: CURRENT_FORMAT_VERSION,
        payload,
    };
    let encoded = envelope.encode_to_vec();
    if encoded.len() > MAX_MANIFEST_BYTES {
        return Err(ManifestError::validation(format!(
            "Signed manifest is {} bytes; maximum is {MAX_MANIFEST_BYTES} bytes.",
            encoded.len()
        )));
    }
    Ok(encoded)
}

pub fn public_key_hex(private_key_hex: &str) -> Result<String, ManifestError> {
    let key = parse_private_key(private_key_hex)?;
    Ok(hex::encode(key.verifying_key().to_bytes()))
}

pub fn verify_signature(
    envelope: &SignedManifestEnvelope,
    public_key_hex: &str,
) -> Result<bool, ManifestError> {
    let key_bytes = hex::decode(public_key_hex.trim())
        .map_err(|error| ManifestError::Signature(format!("invalid public key hex: {error}")))?;
    let key_array: [u8; 32] = key_bytes
        .as_slice()
        .try_into()
        .map_err(|_| ManifestError::Signature("Ed25519 public key must be 32 bytes".into()))?;
    let verifying_key = VerifyingKey::from_bytes(&key_array)
        .map_err(|error| ManifestError::Signature(error.to_string()))?;
    let signature_bytes: [u8; 64] = envelope
        .signature
        .as_slice()
        .try_into()
        .map_err(|_| ManifestError::Signature("signature must be 64 bytes".into()))?;
    let signature = Signature::from_bytes(&signature_bytes);
    let message = signing_message(
        envelope.format_version,
        envelope.public_key_id.as_deref(),
        &envelope.payload,
    );
    Ok(verifying_key.verify(&message, &signature).is_ok())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureInspection {
    pub status: String,
    pub algorithm: String,
    pub format_version: i32,
    pub public_key_id: Option<String>,
    pub signature_size_bytes: usize,
    pub payload_size_bytes: usize,
    pub envelope_size_bytes: usize,
    pub signer_key_hex: Option<String>,
}

pub fn inspect_signature(
    envelope: &SignedManifestEnvelope,
    trusted_public_keys: &[String],
) -> SignatureInspection {
    let mut status = if trusted_public_keys.is_empty() {
        "unknown_key".to_string()
    } else {
        "invalid".to_string()
    };
    let mut signer = None;
    for key in trusted_public_keys {
        match verify_signature(envelope, key) {
            Ok(true) => {
                status = "valid".to_string();
                signer = Some(key.clone());
                break;
            }
            Ok(false) => {}
            Err(_) => {}
        }
    }
    SignatureInspection {
        status,
        algorithm: envelope.algorithm.clone(),
        format_version: envelope.format_version,
        public_key_id: envelope.public_key_id.clone(),
        signature_size_bytes: envelope.signature.len(),
        payload_size_bytes: envelope.payload.len(),
        envelope_size_bytes: envelope.encode_to_vec().len(),
        signer_key_hex: signer,
    }
}

pub fn target_label(target: &ArtifactTarget) -> String {
    match (target.operating_system.as_deref(), target.architecture.as_deref()) {
        (Some(os), Some(arch)) => format!("{arch}-{os}"),
        (None, Some(arch)) => arch.to_string(),
        _ => target_format_name(target.format).to_lowercase(),
    }
}

pub fn empty_manifest() -> WasmlineManifest {
    WasmlineManifest {
        plugin_id: String::new(),
        version: String::new(),
        version_code: 0,
        display_name: None,
        author: None,
        description: None,
        icon_url: None,
        home_page_url: None,
        build_timestamp: 0,
        metadata: std::collections::HashMap::new(),
        runtime_contract: Some(RuntimeContract {
            execution_model: 0,
            invocation_protocol: 0,
            export_name: None,
            contract_metadata: std::collections::HashMap::new(),
            raw_abi: None,
        }),
        aot_compatibility_profiles: Vec::new(),
        artifact_targets: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_roundtrip_verifies() {
        let mut manifest = empty_manifest();
        manifest.plugin_id = "demo.plugin".into();
        manifest.version = "1.0.0".into();
        manifest.version_code = 1;
        manifest.build_timestamp = 1;
        manifest.aot_compatibility_profiles.push(wasmline_ui_proto::AotCompatibilityProfile {
            id: format!("sha256:{}", "a".repeat(64)),
            artifact_backend: 0,
            wasmtime_version: "50.0.1".into(),
            wasmtime_distribution_version: "50.0.1.1".into(),
            compile_profile_schema_version: 1,
        });
        manifest.artifact_targets.push(ArtifactTarget {
            format: 1,
            operating_system: Some("linux".into()),
            architecture: Some("x86_64".into()),
            pointer_width: Some(64),
            cpu_feature_profile: Some("baseline-v1".into()),
            variants: vec![ArtifactVariant {
                aot_compatibility_profile_ids: vec![format!("sha256:{}", "a".repeat(64))],
                sha256: "b".repeat(64),
                size_bytes: 42,
            }],
        });
        let private_key = "11".repeat(32);
        let bytes = sign_manifest(&manifest, &private_key, Some("test-key")).unwrap();
        let (envelope, decoded) = decode_signed_manifest(&bytes).unwrap();
        let public = public_key_hex(&private_key).unwrap();
        assert!(verify_signature(&envelope, &public).unwrap());
        assert_eq!(decoded.plugin_id, "demo.plugin");
        assert_eq!(
            inspect_signature(&envelope, &[public]).status,
            "valid"
        );
    }
}
