use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use wasmline_ui_proto::EngineKind;

use super::{compute_profile_id, validate_catalog, AotCompatibilityCatalog, AotCompatibilityProfileSpec, AotError, BUNDLED_CATALOG_JSON, BUNDLED_LOCK_JSON};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AotCompatibilityLock {
    pub schema_version: u32,
    pub generated_by: String,
    pub source_catalog: String,
    pub current_default_profile_ids_by_backend: BTreeMap<EngineKind, String>,
    pub release_catalog: AotCompatibilityCatalog,
    pub profiles: Vec<AotCompatibilityProfileSpec>,
    pub profile_compiler_bindings: Vec<ProfileCompilerBinding>,
    pub compiler_assets: Vec<CompilerAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProfileCompilerBinding {
    pub profile_id: String,
    pub artifact_backend: EngineKind,
    pub build_host: String,
    pub compiler_archive_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CompilerAsset {
    pub build_host: String,
    pub distribution: String,
    pub archive_format: String,
    pub asset_id: String,
    pub archive_name: String,
    pub download_urls: Vec<String>,
    pub archive_sha256: String,
    pub archive_size: u64,
    pub executable_relative_path: String,
    #[serde(rename = "executableSha256")]
    pub executable_sha256: String,
}

pub fn bundled_lock() -> Result<AotCompatibilityLock, AotError> {
    let lock: AotCompatibilityLock = serde_json::from_str(BUNDLED_LOCK_JSON)?;
    validate_lock(&lock)?;
    Ok(lock)
}

pub fn bundled_catalog() -> Result<AotCompatibilityCatalog, AotError> {
    Ok(serde_json::from_str(BUNDLED_CATALOG_JSON)?)
}

pub fn validate_lock(lock: &AotCompatibilityLock) -> Result<(), AotError> {
    for profile in &lock.profiles {
        let computed = compute_profile_id(profile);
        if computed != profile.id {
            return Err(AotError::Message(format!(
                "profile '{}' does not match its canonical digest '{}'",
                profile.id, computed
            )));
        }
    }
    validate_catalog(&lock.release_catalog)?;
    Ok(())
}

pub fn compiler_assets_for_profile(lock: &AotCompatibilityLock, profile_id: &str) -> Vec<CompilerAsset> {
    let archive_hashes = lock
        .profile_compiler_bindings
        .iter()
        .filter(|binding| binding.profile_id == profile_id)
        .map(|binding| binding.compiler_archive_sha256.clone())
        .collect::<BTreeSet<_>>();
    lock.compiler_assets
        .iter()
        .filter(|asset| archive_hashes.contains(&asset.archive_sha256))
        .cloned()
        .collect()
}

/// Returns a compiler asset matching a profile and build host.
pub fn compiler_asset_for(
    lock: &AotCompatibilityLock,
    profile_id: &str,
    build_host: &str,
) -> Option<CompilerAsset> {
    let binding = lock
        .profile_compiler_bindings
        .iter()
        .find(|binding| binding.profile_id == profile_id && binding.build_host == build_host)?;
    lock.compiler_assets.iter().find(|asset| {
        asset.archive_sha256 == binding.compiler_archive_sha256 && asset.build_host == binding.build_host
    }).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiler_digest_preserves_locked_key_and_camel_case_contract() {
        let lock = bundled_lock().unwrap();
        let asset = &lock.compiler_assets[0];
        let resource: serde_json::Value = serde_json::from_str(BUNDLED_LOCK_JSON).unwrap();
        let locked_asset = &resource["compilerAssets"][0];
        let literal = "executableSha256";
        let ordinary = ["executable", "Sha256"].concat();
        // These are the same actual wire name, not two independent fields.
        assert_eq!(literal, ordinary.as_str());
        let serialized = serde_json::to_value(asset).unwrap();
        assert_eq!(&serialized, locked_asset);
        assert_eq!(serialized[literal], asset.executable_sha256);
        assert_eq!(serialized[ordinary.as_str()], asset.executable_sha256);
        let read_literal: CompilerAsset = serde_json::from_value(locked_asset.clone()).unwrap();
        assert_eq!(&read_literal, asset);

        let mut camel_case_input = serialized;
        let object = camel_case_input.as_object_mut().unwrap();
        let digest = object.remove(literal).unwrap();
        object.insert(ordinary, digest);
        assert_eq!(&camel_case_input, locked_asset);
        let read_ordinary: CompilerAsset = serde_json::from_value(camel_case_input).unwrap();
        assert_eq!(&read_ordinary, asset);
    }

    #[test]
    fn compiler_binding_requires_full_profile_id_and_build_host() {
        let lock = bundled_lock().unwrap();
        let binding = &lock.profile_compiler_bindings[0];
        assert!(compiler_asset_for(&lock, &binding.profile_id, &binding.build_host).is_some());
        assert!(compiler_asset_for(&lock, &binding.profile_id[..16], &binding.build_host).is_none());
        assert!(compiler_asset_for(&lock, &binding.profile_id, "not-a-build-host").is_none());
    }
}
