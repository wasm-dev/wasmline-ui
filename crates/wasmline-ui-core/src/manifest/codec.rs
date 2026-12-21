use prost::Message;
use wasmline_ui_proto::{SignedManifestEnvelope, WasmlineManifest};

use super::{canonicalize_manifest, validate_envelope, validate_manifest, ManifestError, MAX_MANIFEST_BYTES, SIGNATURE_ALGORITHM};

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
