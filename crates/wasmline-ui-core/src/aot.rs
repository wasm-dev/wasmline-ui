use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use wasmline_ui_proto::{ArtifactFormat, EngineKind};

pub const BUNDLED_CATALOG_JSON: &str = include_str!("../resources/aot-compatibility.json");
pub const BUNDLED_LOCK_JSON: &str = include_str!("../resources/aot-compatibility-lock.json");

#[derive(Debug, Error)]
pub enum AotError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Message(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotCompatibilityCatalog {
    pub schema_version: u32,
    pub current_wasmline_version: String,
    pub minimum_supported_wasmline_version: String,
    pub ranges: Vec<AotReleaseRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotReleaseRange {
    pub from_wasmline_version: String,
    pub aot_generation: u32,
    pub wasmtime_distribution_version: String,
    pub changed_backends: Vec<EngineKind>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profile_ids_by_backend: BTreeMap<EngineKind, String>,
}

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
    pub executable_sha256: String,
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

pub fn bundled_lock() -> Result<AotCompatibilityLock, AotError> {
    let lock: AotCompatibilityLock = serde_json::from_str(BUNDLED_LOCK_JSON)?;
    validate_lock(&lock)?;
    Ok(lock)
}

pub fn bundled_catalog() -> Result<AotCompatibilityCatalog, AotError> {
    Ok(serde_json::from_str(BUNDLED_CATALOG_JSON)?)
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

pub fn validate_catalog(catalog: &AotCompatibilityCatalog) -> Result<(), AotError> {
    if catalog.ranges.is_empty() {
        return Err(AotError::Message("catalog has no ranges".into()));
    }
    let mut previous: Option<&str> = None;
    for (index, range) in catalog.ranges.iter().enumerate() {
        if range.aot_generation != (index + 1) as u32 {
            return Err(AotError::Message(
                "AOT generations must start at 1 and increase without gaps".into(),
            ));
        }
        if let Some(prev) = previous {
            if compare_wasmline_versions(prev, &range.from_wasmline_version) >= 0 {
                return Err(AotError::Message(
                    "AOT range starts must be strictly increasing".into(),
                ));
            }
        }
        previous = Some(&range.from_wasmline_version);
    }
    Ok(())
}

pub fn compare_wasmline_versions(left: &str, right: &str) -> i32 {
    let parse = |value: &str| -> (Vec<u64>, u8, u64) {
        let (base, suffix) = value.split_once('-').unwrap_or((value, ""));
        let parts = base
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>();
        let (stage, number) = if suffix.is_empty() {
            (2u8, 0u64)
        } else if let Some(rest) = suffix.strip_prefix("alpha") {
            (0u8, rest.parse().unwrap_or(0))
        } else if let Some(rest) = suffix.strip_prefix("beta") {
            (1u8, rest.parse().unwrap_or(0))
        } else {
            (2u8, 0)
        };
        (parts, stage, number)
    };
    let (lp, ls, ln) = parse(left);
    let (rp, rs, rn) = parse(right);
    for index in 0..lp.len().max(rp.len()) {
        let a = lp.get(index).copied().unwrap_or(0);
        let b = rp.get(index).copied().unwrap_or(0);
        if a != b {
            return if a < b { -1 } else { 1 };
        }
    }
    if ls != rs {
        return if ls < rs { -1 } else { 1 };
    }
    if ln != rn {
        return if ln < rn { -1 } else { 1 };
    }
    0
}

/// Returns the 1-based generation whose range contains a concrete wasmline version.
pub fn generation_for_version(
    catalog: &AotCompatibilityCatalog,
    version: &str,
) -> Result<u32, AotError> {
    for (index, range) in catalog.ranges.iter().enumerate() {
        let next_start = catalog.ranges.get(index + 1).map(|r| r.from_wasmline_version.as_str());
        let after_start = compare_wasmline_versions(version, &range.from_wasmline_version) >= 0;
        let before_next = next_start
            .map(|next| compare_wasmline_versions(version, next) < 0)
            .unwrap_or(true);
        if after_start && before_next {
            return Ok(range.aot_generation);
        }
    }
    Err(AotError::Message(format!(
        "version '{version}' is outside the catalog range"
    )))
}

/// Resolves the AOT generation selection strategies shared with the Gradle/CLI selector.
pub fn resolve_selection(
    catalog: &AotCompatibilityCatalog,
    strategies: &[String],
) -> Result<Vec<u32>, AotError> {
    validate_catalog(catalog)?;
    if catalog.ranges.is_empty() {
        return Err(AotError::Message("catalog has no ranges".into()));
    }
    let mut selected = BTreeSet::new();
    let effective: Vec<String> = if strategies.is_empty() {
        vec!["current".to_string()]
    } else {
        strategies
            .iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect()
    };
    if effective.is_empty() {
        selected.insert(catalog.ranges.last().unwrap().aot_generation);
    }
    for strategy in effective {
        match strategy.as_str() {
            "current" | "latest" => {
                selected.insert(catalog.ranges.last().unwrap().aot_generation);
            }
            "earliest" => {
                selected.insert(catalog.ranges.first().unwrap().aot_generation);
            }
            "all" => {
                for range in &catalog.ranges {
                    selected.insert(range.aot_generation);
                }
            }
            other if other.contains("..") => {
                let (min, max) = other.split_once("..").unwrap_or((other, other));
                let interval_start = if min.is_empty() {
                    catalog.minimum_supported_wasmline_version.clone()
                } else {
                    min.to_string()
                };
                let interval_end = if max.is_empty() {
                    catalog.current_wasmline_version.clone()
                } else {
                    max.to_string()
                };
                for index in 0..catalog.ranges.len() {
                    let range = &catalog.ranges[index];
                    let range_start = range.from_wasmline_version.clone();
                    let range_end = catalog
                        .ranges
                        .get(index + 1)
                        .map(|next| next.from_wasmline_version.clone())
                        .unwrap_or_else(|| catalog.current_wasmline_version.clone());
                    let intersects = compare_wasmline_versions(&range_end, &interval_start) >= 0
                        && compare_wasmline_versions(&range_start, &interval_end) <= 0;
                    if intersects {
                        selected.insert(range.aot_generation);
                    }
                }
            }
            other if other.contains(':') => {
                let parts = other.split(':').collect::<Vec<_>>();
                let anchor = match parts.first().copied().unwrap_or("current") {
                    "latest" => catalog.ranges.len() - 1,
                    "earliest" => 0,
                    _ => catalog.ranges.len() - 1,
                };
                let mut before = 0usize;
                let mut after = 0usize;
                for part in parts.iter().skip(1) {
                    if let Some(value) = part.strip_prefix("before=") {
                        before = value.parse().unwrap_or(0);
                    } else if let Some(value) = part.strip_prefix("after=") {
                        after = value.parse().unwrap_or(0);
                    } else if let Ok(value) = part.parse::<usize>() {
                        after = value;
                    }
                }
                let start = anchor.saturating_sub(before);
                let end = (anchor + after).min(catalog.ranges.len() - 1);
                for index in start..=end {
                    selected.insert(catalog.ranges[index].aot_generation);
                }
            }
            version => {
                let generation = generation_for_version(catalog, version)?;
                selected.insert(generation);
            }
        }
    }
    if selected.is_empty() {
        return Err(AotError::Message(format!(
            "AOT selection {:?} resolved to no generation",
            strategies
        )));
    }
    Ok(selected.into_iter().collect())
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TargetSpec {
    pub requested_target: String,
    pub normalized_target: String,
    pub artifact_backend: EngineKind,
    pub format: ArtifactFormat,
    pub operating_system: Option<String>,
    pub architecture: String,
    pub pointer_width: u32,
    pub cpu_feature_profile: Option<String>,
}

pub fn default_targets() -> Vec<String> {
    vec![
        "pulley32".into(),
        "pulley64".into(),
        "x86_64-linux".into(),
        "aarch64-linux".into(),
        "aarch64-android".into(),
        "aarch64-macos".into(),
        "x86_64-windows".into(),
    ]
}

pub fn normalize_target(target: &str) -> String {
    match target.trim() {
        "x86_64-linux" => "x86_64-unknown-linux-gnu".into(),
        "aarch64-linux" => "aarch64-unknown-linux-gnu".into(),
        "aarch64-android" => "aarch64-linux-android".into(),
        "armv7-android" => "armv7-linux-androideabi".into(),
        "x86-android" => "i686-linux-android".into(),
        "x86_64-android" => "x86_64-linux-android".into(),
        "aarch64-macos" => "aarch64-apple-darwin".into(),
        "x86_64-macos" => "x86_64-apple-darwin".into(),
        "aarch64-ios" => "aarch64-apple-ios".into(),
        "aarch64-ios-sim" => "aarch64-apple-ios-sim".into(),
        "x86_64-windows" => "x86_64-pc-windows-msvc".into(),
        other => other.to_string(),
    }
}

pub fn parse_target(normalized: &str) -> (String, Option<String>) {
    if normalized.starts_with("pulley32") || normalized.starts_with("pulley64") {
        return (normalized.split('-').next().unwrap_or(normalized).to_string(), None);
    }
    let parts = normalized.split('-').collect::<Vec<_>>();
    let os = if parts.len() >= 3 {
        match parts[2] {
            "android" => "android",
            "darwin" | "macos" => "macos",
            "ios" => "ios",
            "linux" => "linux",
            "windows" => "windows",
            other => other,
        }
    } else if parts.len() == 2 {
        match parts[1] {
            "android" => "android",
            "darwin" | "macos" => "macos",
            "ios" => "ios",
            "linux" => "linux",
            "windows" => "windows",
            other => other,
        }
    } else {
        return (parts.first().copied().unwrap_or("").to_string(), None);
    };
    (parts.first().copied().unwrap_or("").to_string(), Some(os.to_string()))
}

pub fn create_targets(targets: &[String]) -> Result<Vec<TargetSpec>, AotError> {
    let effective = if targets.is_empty() {
        default_targets()
    } else {
        targets.iter().map(|target| target.trim().to_string()).collect()
    };
    let safe = regex::Regex::new(r"^[A-Za-z0-9._-]+$").unwrap();
    let mut results = Vec::new();
    for requested in effective {
        if !safe.is_match(&requested) {
            return Err(AotError::Message(format!(
                "AOT target may contain only letters, digits, dot, underscore and dash: '{requested}'"
            )));
        }
        let normalized = normalize_target(&requested);
        let (raw_arch, os) = parse_target(&normalized);
        if raw_arch == "pulley32" || raw_arch == "pulley64" {
            results.push(TargetSpec {
                requested_target: requested,
                normalized_target: normalized,
                artifact_backend: EngineKind::Pulley,
                format: ArtifactFormat::Pwasm,
                operating_system: None,
                architecture: raw_arch.clone(),
                pointer_width: if raw_arch == "pulley32" { 32 } else { 64 },
                cpu_feature_profile: None,
            });
            continue;
        }
        let operating_system = os.ok_or_else(|| {
            AotError::Message(format!(
                "Cranelift AOT target must identify an operating system: '{requested}'"
            ))
        })?;
        if operating_system == "ios" {
            return Err(AotError::Message(format!(
                "iOS artifacts must use portable pulley64 PWASM instead of '{requested}'"
            )));
        }
        let architecture = match raw_arch.as_str() {
            "amd64" => "x86_64",
            "i386" | "i586" | "i686" => "x86",
            "arm64" => "aarch64",
            other => other,
        }
        .to_string();
        if !matches!(architecture.as_str(), "aarch64" | "x86_64" | "x86") {
            return Err(AotError::Message(format!(
                "Unsupported AOT target architecture '{architecture}'"
            )));
        }
        let pointer_width = if architecture == "x86" { 32 } else { 64 };
        if operating_system == "android" && pointer_width == 32 {
            return Err(AotError::Message(format!(
                "32-bit Android artifacts must use portable pulley32 PWASM instead of '{requested}'"
            )));
        }
        results.push(TargetSpec {
            requested_target: requested,
            normalized_target: normalized,
            artifact_backend: EngineKind::Cranelift,
            format: ArtifactFormat::Cwasm,
            operating_system: Some(operating_system),
            architecture,
            pointer_width,
            cpu_feature_profile: Some("baseline-v1".into()),
        });
    }
    let mut duplicates = BTreeSet::new();
    for target in &results {
        if !duplicates.insert(target.normalized_target.clone()) {
            return Err(AotError::Message(format!(
                "Duplicate AOT targets after normalization: {}",
                target.normalized_target
            )));
        }
    }
    results.sort_by(|a, b| {
        (a.artifact_backend, a.normalized_target.as_str()).cmp(&(b.artifact_backend, b.normalized_target.as_str()))
    });
    Ok(results)
}

pub fn artifact_extension(format: ArtifactFormat) -> &'static str {
    match format {
        ArtifactFormat::RawWasm => "wasm",
        ArtifactFormat::Cwasm => "cwasm",
        ArtifactFormat::Pwasm => "pwasm",
    }
}

pub fn artifact_relative_path(sha256: &str, format: ArtifactFormat) -> String {
    format!(
        "artifacts/sha256/{}/{sha256}.{}",
        &sha256[..2],
        artifact_extension(format)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_profile_ids_match_canonical_digest() {
        let lock = bundled_lock().unwrap();
        for profile in &lock.profiles {
            assert_eq!(compute_profile_id(profile), profile.id);
        }
    }

    #[test]
    fn resolves_current_generation() {
        let lock = bundled_lock().unwrap();
        let resolved = resolve_profiles(&lock, &["current".into()], &BTreeSet::new()).unwrap();
        assert_eq!(resolved.generations, vec![1]);
        assert_eq!(resolved.profiles.len(), 2);
    }

    #[test]
    fn target_normalization_matches_wasmline() {
        let targets = create_targets(&["pulley64".into(), "x86_64-linux".into()]).unwrap();
        assert_eq!(targets[0].artifact_backend, EngineKind::Pulley);
        assert_eq!(targets[1].format, ArtifactFormat::Cwasm);
    }
}
