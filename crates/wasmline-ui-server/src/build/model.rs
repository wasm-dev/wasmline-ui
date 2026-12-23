use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use wasmline_ui_core::aot::AotCompatibilityProfileSpec;
use wasmline_ui_core::compiler::AotCompileOptions;
use wasmline_ui_core::EngineKind;
use wasmline_ui_proto::ArtifactFormat;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BuildRequest {
    pub execution_model: Option<String>,
    pub invocation_protocol: Option<String>,
    pub export_name: Option<String>,
    pub contract_metadata: HashMap<String, String>,
    pub generations: Vec<String>,
    pub targets: Vec<String>,
    pub backends: Vec<String>,
    pub auto_download: Option<bool>,
    pub publish_raw_wasm: Option<bool>,
    pub max_parallel: Option<usize>,
    pub force_rebuild: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeContractRecord {
    pub execution_model: String,
    pub invocation_protocol: String,
    pub export_name: Option<String>,
    #[serde(default)]
    pub contract_metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledOutputRecord {
    pub requested_target: String,
    pub normalized_target: String,
    pub format: ArtifactFormat,
    pub artifact_backend: Option<EngineKind>,
    pub aot_compatibility_profile_id: Option<String>,
    pub operating_system: Option<String>,
    pub architecture: String,
    pub pointer_width: u32,
    pub cpu_feature_profile: Option<String>,
    pub sha256: String,
    pub size_bytes: u64,
    pub content_relative_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompilerProvenanceRecord {
    pub profile_id: String,
    pub artifact_backend: EngineKind,
    pub wasmtime_version: String,
    pub wasmtime_distribution_version: String,
    pub build_host: String,
    pub compiler_archive_sha256: String,
    #[serde(rename = "compilerExecutableSha256")]
    pub compiler_executable_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactVariantRecord {
    pub aot_compatibility_profile_ids: Vec<String>,
    pub sha256: String,
    pub size_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactTargetRecord {
    pub format: ArtifactFormat,
    pub operating_system: Option<String>,
    pub architecture: Option<String>,
    pub pointer_width: Option<i32>,
    pub cpu_feature_profile: Option<String>,
    pub variants: Vec<ArtifactVariantRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildRecord {
    pub schema_version: u32,
    pub input_file: String,
    pub input_sha256: String,
    pub runtime_contract: RuntimeContractRecord,
    pub resolved_profiles: Vec<AotCompatibilityProfileSpec>,
    pub requested_targets: Vec<String>,
    pub compiled_outputs: Vec<CompiledOutputRecord>,
    pub compiler_provenance: Vec<CompilerProvenanceRecord>,
    pub compile_options: AotCompileOptions,
    pub artifact_targets: Vec<ArtifactTargetRecord>,
    pub aot_compatibility_selector: String,
    pub selected_aot_generations: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobView {
    pub id: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub input_name: String,
    pub input_sha256: String,
    pub input_size: i64,
    pub request: serde_json::Value,
    pub error: Option<String>,
    pub logs: Option<String>,
    pub record: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignManifestRequest {
    pub build_id: String,
    pub plugin_id: String,
    pub version: String,
    #[serde(default)]
    pub version_code: Option<i64>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub home_page_url: Option<String>,
    #[serde(default)]
    pub build_timestamp: Option<i64>,
    #[serde(default)]
    pub public_key_id: Option<String>,
    #[serde(default)]
    pub metadata: Option<HashMap<String, String>>,
}

/// Only the worker/lifecycle module writes these existing SQLite status strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}
