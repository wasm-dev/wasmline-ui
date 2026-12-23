use std::collections::{BTreeMap, BTreeSet};

use anyhow::{bail, Result};
use wasmline_ui_core::aot::AotCompatibilityProfileSpec;
use wasmline_ui_proto::{AotCompatibilityProfile, ArtifactFormat, ArtifactTarget, ArtifactVariant, RuntimeContract};

use super::{ArtifactTargetRecord, ArtifactVariantRecord, CompiledOutputRecord, RuntimeContractRecord};

impl ArtifactTargetRecord {
    pub fn to_proto(&self) -> ArtifactTarget {
        ArtifactTarget {
            format: self.format as i32,
            operating_system: self.operating_system.clone(),
            architecture: self.architecture.clone(),
            pointer_width: self.pointer_width,
            cpu_feature_profile: self.cpu_feature_profile.clone(),
            variants: self
                .variants
                .iter()
                .map(|variant| ArtifactVariant {
                    aot_compatibility_profile_ids: variant.aot_compatibility_profile_ids.clone(),
                    sha256: variant.sha256.clone(),
                    size_bytes: variant.size_bytes,
                })
                .collect(),
        }
    }
}

pub(super) fn aggregate_targets(outputs: &[CompiledOutputRecord]) -> Vec<ArtifactTargetRecord> {
    #[derive(Clone)]
    struct Group {
        format: ArtifactFormat,
        operating_system: Option<String>,
        architecture: Option<String>,
        pointer_width: Option<i32>,
        cpu_feature_profile: Option<String>,
        variants: BTreeMap<(String, i64), BTreeSet<String>>,
    }
    let mut groups: BTreeMap<(String, String, String, String, String), Group> = BTreeMap::new();
    for output in outputs {
        let key = (
            output.format.as_str().to_string(),
            output.operating_system.clone().unwrap_or_default(),
            output.architecture.clone(),
            output.pointer_width.to_string(),
            output.cpu_feature_profile.clone().unwrap_or_default(),
        );
        let group = groups.entry(key).or_insert_with(|| Group {
            format: output.format,
            operating_system: output.operating_system.clone(),
            architecture: Some(output.architecture.clone()),
            pointer_width: Some(output.pointer_width as i32),
            cpu_feature_profile: output.cpu_feature_profile.clone(),
            variants: BTreeMap::new(),
        });
        let entry = group
            .variants
            .entry((output.sha256.clone(), output.size_bytes as i64))
            .or_default();
        if let Some(profile_id) = &output.aot_compatibility_profile_id {
            entry.insert(profile_id.clone());
        }
    }
    groups
        .into_values()
        .map(|group| {
            let mut variants = group
                .variants
                .into_iter()
                .map(|((sha256, size_bytes), profile_ids)| ArtifactVariantRecord {
                    aot_compatibility_profile_ids: profile_ids.into_iter().collect(),
                    sha256,
                    size_bytes,
                })
                .collect::<Vec<_>>();
            variants.sort_by(|a, b| {
                (a.aot_compatibility_profile_ids.join("\0"), a.sha256.as_str())
                    .cmp(&(b.aot_compatibility_profile_ids.join("\0"), b.sha256.as_str()))
            });
            ArtifactTargetRecord {
                format: group.format,
                operating_system: group.operating_system,
                architecture: group.architecture,
                pointer_width: group.pointer_width,
                cpu_feature_profile: group.cpu_feature_profile,
                variants,
            }
        })
        .collect()
}

/// Builds the protobuf RuntimeContract, optionally attaching derived RawAbiMetadata for RAW_EXPORT.
pub fn runtime_contract_to_proto_with_raw_abi(
    record: &RuntimeContractRecord,
    raw_abi: Option<wasmline_ui_proto::RawAbiMetadata>,
) -> Result<RuntimeContract> {
    let execution_model = match record.execution_model.as_str() {
        "CORE_WASM" => wasmline_ui_proto::ExecutionModel::CoreWasm as i32,
        "COMPONENT_MODEL" => wasmline_ui_proto::ExecutionModel::ComponentModel as i32,
        other => bail!("unsupported execution model '{other}'"),
    };
    let invocation_protocol = match record.invocation_protocol.as_str() {
        "WASMLINE_SERVICE" => wasmline_ui_proto::InvocationProtocol::WasmlineService as i32,
        "COMPONENT_EXPORT" => wasmline_ui_proto::InvocationProtocol::ComponentExport as i32,
        "RAW_EXPORT" => wasmline_ui_proto::InvocationProtocol::RawExport as i32,
        other => bail!("unsupported invocation protocol '{other}'"),
    };
    Ok(RuntimeContract {
        execution_model,
        invocation_protocol,
        export_name: record.export_name.clone(),
        contract_metadata: record.contract_metadata.clone(),
        raw_abi,
    })
}

pub fn profile_to_proto(profile: &AotCompatibilityProfileSpec) -> AotCompatibilityProfile {
    AotCompatibilityProfile {
        id: profile.id.clone(),
        artifact_backend: profile.artifact_backend as i32,
        wasmtime_version: profile.wasmtime_version.clone(),
        wasmtime_distribution_version: profile.wasmtime_distribution_version.clone(),
        compile_profile_schema_version: profile.compile_profile_schema_version as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::{BuildRecord, CompilerProvenanceRecord};
    use wasmline_ui_core::{compiler::AotCompileOptions, EngineKind};

    const LITERAL_EXECUTABLE_DIGEST: &str = "compilerExecutableSha256";
    const ORDINARY_EXECUTABLE_DIGEST: &str = concat!("compiler", "Executable", "Sha256");

    fn provenance() -> CompilerProvenanceRecord {
        CompilerProvenanceRecord {
            profile_id: format!("sha256:{}", "a".repeat(64)), artifact_backend: EngineKind::Pulley,
            wasmtime_version: "50.0.1".into(), wasmtime_distribution_version: "locked-distribution".into(),
            build_host: "x86_64-linux".into(), compiler_archive_sha256: "b".repeat(64),
            compiler_executable_sha256: "c".repeat(64),
        }
    }

    fn record() -> BuildRecord {
        BuildRecord {
            schema_version: 1, input_file: "input.wasm".into(), input_sha256: "d".repeat(64),
            runtime_contract: RuntimeContractRecord {
                execution_model: "CORE_WASM".into(), invocation_protocol: "WASMLINE_SERVICE".into(),
                export_name: None, contract_metadata: Default::default(),
            },
            resolved_profiles: vec![], requested_targets: vec![], compiled_outputs: vec![],
            compiler_provenance: vec![provenance()], compile_options: AotCompileOptions::default(),
            artifact_targets: vec![], aot_compatibility_selector: "generations".into(), selected_aot_generations: vec![1],
        }
    }

    #[test]
    fn provenance_preserves_canonical_key_and_camel_case_input() {
        let expected = provenance();
        assert_eq!(LITERAL_EXECUTABLE_DIGEST, ORDINARY_EXECUTABLE_DIGEST);
        let serialized = serde_json::to_value(&expected).unwrap();
        assert_eq!(serialized, serde_json::json!({
            "profileId": expected.profile_id,
            "artifactBackend": "PULLEY",
            "wasmtimeVersion": expected.wasmtime_version,
            "wasmtimeDistributionVersion": expected.wasmtime_distribution_version,
            "buildHost": expected.build_host,
            "compilerArchiveSha256": expected.compiler_archive_sha256,
            "compilerExecutableSha256": expected.compiler_executable_sha256,
        }));
        assert_eq!(serialized.as_object().unwrap().len(), 7);
        assert_eq!(serialized[LITERAL_EXECUTABLE_DIGEST], expected.compiler_executable_sha256);
        let from_literal: CompilerProvenanceRecord = serde_json::from_value(serialized.clone()).unwrap();
        assert_eq!(from_literal.compiler_executable_sha256, expected.compiler_executable_sha256);
        let mut camel_case_input = serialized.clone();
        let object = camel_case_input.as_object_mut().unwrap();
        let digest = object.remove(LITERAL_EXECUTABLE_DIGEST).unwrap();
        object.insert(ORDINARY_EXECUTABLE_DIGEST.into(), digest);
        assert_eq!(camel_case_input, serialized);
        let from_ordinary: CompilerProvenanceRecord = serde_json::from_value(camel_case_input).unwrap();
        assert_eq!(from_ordinary.compiler_executable_sha256, expected.compiler_executable_sha256);
    }

    #[test]
    fn stored_record_roundtrips_without_provenance_projection() {
        let stored = serde_json::to_value(record()).unwrap();
        assert_eq!(stored["schemaVersion"], 1);
        assert_eq!(stored["compilerProvenance"][0].as_object().unwrap().len(), 7);
        assert_eq!(stored["compilerProvenance"][0][LITERAL_EXECUTABLE_DIGEST], "c".repeat(64));
        let decoded: BuildRecord = serde_json::from_value(stored.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), stored);
        let mut camel_case_input = stored.clone();
        let object = camel_case_input["compilerProvenance"][0].as_object_mut().unwrap();
        let digest = object.remove(LITERAL_EXECUTABLE_DIGEST).unwrap();
        object.insert(ORDINARY_EXECUTABLE_DIGEST.into(), digest);
        assert_eq!(camel_case_input, stored);
        let decoded: BuildRecord = serde_json::from_value(camel_case_input).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), stored);
    }

    #[test]
    fn identical_artifact_bytes_merge_sorted_full_profile_ids() {
        let output = CompiledOutputRecord {
            requested_target: "pulley64".into(), normalized_target: "pulley64".into(), format: ArtifactFormat::Pwasm,
            artifact_backend: Some(EngineKind::Pulley), aot_compatibility_profile_id: Some("profile-b".into()),
            operating_system: None, architecture: "pulley64".into(), pointer_width: 64, cpu_feature_profile: None,
            sha256: "a".repeat(64), size_bytes: 42, content_relative_path: "content.pwasm".into(),
        };
        let mut second = output.clone();
        second.aot_compatibility_profile_id = Some("profile-a".into());
        let targets = aggregate_targets(&[output, second]);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].variants.len(), 1);
        assert_eq!(targets[0].variants[0].aot_compatibility_profile_ids, vec!["profile-a", "profile-b"]);
        assert_eq!(targets[0].to_proto().format, ArtifactFormat::Pwasm as i32);
    }
}
