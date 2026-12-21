use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use wasmline_ui_proto::EngineKind;

use super::{compiler_assets_for_profile, resolve_selection, AotCompatibilityLock, AotError, CompilerAsset};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotCompatibilityProfileSpec {
    pub id: String,
    pub artifact_backend: EngineKind,
    pub wasmtime_version: String,
    pub wasmtime_distribution_version: String,
    pub wasmtime_source_revision: String,
    pub serialized_artifact_format_identity: String,
    pub compile_profile_schema_version: u32,
    pub engine_configuration_profile: String,
    pub introduced_in_wasmline_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileMatrixEntry {
    pub profile: AotCompatibilityProfileSpec,
    pub generation: u32,
    pub from_wasmline_version: String,
    pub backend_epoch: usize,
    pub compiler_assets: Vec<CompilerAsset>,
}

/// Computes the canonical profile ID using the same field order and domain as the wasmline toolchain.
pub fn compute_profile_id(profile: &AotCompatibilityProfileSpec) -> String {
    let mut fields: Vec<(&str, String)> = vec![
        ("artifactBackend", profile.artifact_backend.as_str().to_string()),
        (
            "compileProfileSchemaVersion",
            profile.compile_profile_schema_version.to_string(),
        ),
        ("engineConfigurationProfile", profile.engine_configuration_profile.clone()),
        (
            "serializedArtifactFormatIdentity",
            profile.serialized_artifact_format_identity.clone(),
        ),
        (
            "wasmtimeDistributionVersion",
            profile.wasmtime_distribution_version.clone(),
        ),
        ("wasmtimeSourceRevision", profile.wasmtime_source_revision.clone()),
        ("wasmtimeVersion", profile.wasmtime_version.clone()),
    ];
    fields.sort_by(|a, b| a.0.cmp(b.0));
    let mut bytes = b"wasmline.aot-compatibility-profile\0".to_vec();
    for (key, value) in fields {
        bytes.extend_from_slice(format!("{key}={value}\n").as_bytes());
    }
    let digest = Sha256::digest(&bytes);
    format!("sha256:{}", hex::encode(digest))
}

#[derive(Debug, Clone)]
pub struct ResolvedProfiles {
    pub generations: Vec<u32>,
    pub profiles: Vec<AotCompatibilityProfileSpec>,
}

pub fn resolve_profiles(
    lock: &AotCompatibilityLock,
    strategies: &[String],
    backends: &BTreeSet<EngineKind>,
) -> Result<ResolvedProfiles, AotError> {
    let generations = resolve_selection(&lock.release_catalog, strategies)?;
    let by_id = lock
        .profiles
        .iter()
        .map(|profile| (profile.id.clone(), profile.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut profile_ids = BTreeSet::new();
    for generation in &generations {
        let range = lock
            .release_catalog
            .ranges
            .iter()
            .find(|range| range.aot_generation == *generation)
            .ok_or_else(|| AotError::Message(format!("unknown generation {generation}")))?;
        for (backend, profile_id) in &range.profile_ids_by_backend {
            if backends.is_empty() || backends.contains(backend) {
                if !by_id.contains_key(profile_id) {
                    return Err(AotError::Message(format!(
                        "generation {generation} references unknown profile '{profile_id}'"
                    )));
                }
                profile_ids.insert(profile_id.clone());
            }
        }
    }
    let mut profiles = Vec::new();
    for id in profile_ids {
        profiles.push(by_id.get(&id).unwrap().clone());
    }
    profiles.sort_by(|a, b| {
        (a.wasmtime_distribution_version.as_str(), a.artifact_backend, &a.id).cmp(&(
            b.wasmtime_distribution_version.as_str(),
            b.artifact_backend,
            &b.id,
        ))
    });
    Ok(ResolvedProfiles {
        generations,
        profiles,
    })
}

/// Computes backend-specific profile epochs from `changedBackends`.
pub fn profile_matrix(lock: &AotCompatibilityLock) -> Vec<ProfileMatrixEntry> {
    let mut epochs: BTreeMap<EngineKind, usize> = BTreeMap::new();
    let mut entries = Vec::new();
    for range in &lock.release_catalog.ranges {
        for backend in [EngineKind::Cranelift, EngineKind::Pulley] {
            if range.changed_backends.contains(&backend) {
                *epochs.entry(backend).or_insert(0) += 1;
            }
        }
        for (backend, profile_id) in &range.profile_ids_by_backend {
            if let Some(profile) = lock.profiles.iter().find(|profile| profile.id == *profile_id) {
                let compiler_assets = compiler_assets_for_profile(lock, profile_id);
                entries.push(ProfileMatrixEntry {
                    profile: profile.clone(),
                    generation: range.aot_generation,
                    from_wasmline_version: range.from_wasmline_version.clone(),
                    backend_epoch: epochs.get(backend).copied().unwrap_or(0),
                    compiler_assets,
                });
            }
        }
    }
    entries
}
