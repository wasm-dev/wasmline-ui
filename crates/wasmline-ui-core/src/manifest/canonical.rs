use std::collections::BTreeMap;

use wasmline_ui_proto::{ArtifactFormat, ArtifactTarget, ArtifactVariant, RuntimeContract, WasmlineManifest};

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


pub(super) fn target_sort_key(target: &ArtifactTarget) -> (String, String, String, String, String) {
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

pub fn target_label(target: &ArtifactTarget) -> String {
    match (target.operating_system.as_deref(), target.architecture.as_deref()) {
        (Some(os), Some(arch)) => format!("{arch}-{os}"),
        (None, Some(arch)) => arch.to_string(),
        _ => target_format_name(target.format).to_lowercase(),
    }
}
