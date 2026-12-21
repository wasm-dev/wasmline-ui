use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use wasmline_ui_proto::{ArtifactFormat, EngineKind};

use super::AotError;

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
