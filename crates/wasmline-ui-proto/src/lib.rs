use prost::Message;
use serde::{Deserialize, Serialize};

/// Signed envelope stored in `manifest.wlm`.
#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignedManifestEnvelope {
    #[prost(bytes = "vec", tag = "1")]
    pub signature: Vec<u8>,
    #[prost(string, tag = "2")]
    pub algorithm: String,
    #[prost(string, optional, tag = "3")]
    pub public_key_id: Option<String>,
    #[prost(int32, tag = "5")]
    pub format_version: i32,
    #[prost(bytes = "vec", tag = "6")]
    pub payload: Vec<u8>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WasmlineManifest {
    #[prost(string, tag = "1")]
    pub plugin_id: String,
    #[prost(string, tag = "2")]
    pub version: String,
    #[prost(int64, tag = "3")]
    pub version_code: i64,
    #[prost(string, optional, tag = "5")]
    pub display_name: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub author: Option<String>,
    #[prost(string, optional, tag = "7")]
    pub description: Option<String>,
    #[prost(string, optional, tag = "8")]
    pub icon_url: Option<String>,
    #[prost(string, optional, tag = "9")]
    pub home_page_url: Option<String>,
    #[prost(int64, tag = "10")]
    pub build_timestamp: i64,
    #[prost(map = "string, string", tag = "11")]
    pub metadata: std::collections::HashMap<String, String>,
    #[prost(message, optional, tag = "13")]
    pub runtime_contract: Option<RuntimeContract>,
    #[prost(message, repeated, tag = "14")]
    pub aot_compatibility_profiles: Vec<AotCompatibilityProfile>,
    #[prost(message, repeated, tag = "15")]
    pub artifact_targets: Vec<ArtifactTarget>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeContract {
    #[prost(enumeration = "ExecutionModel", tag = "1")]
    pub execution_model: i32,
    #[prost(enumeration = "InvocationProtocol", tag = "2")]
    pub invocation_protocol: i32,
    #[prost(string, optional, tag = "3")]
    pub export_name: Option<String>,
    #[prost(map = "string, string", tag = "4")]
    pub contract_metadata: std::collections::HashMap<String, String>,
    #[prost(message, optional, tag = "5")]
    pub raw_abi: Option<RawAbiMetadata>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AotCompatibilityProfile {
    #[prost(string, tag = "1")]
    pub id: String,
    #[prost(enumeration = "EngineKind", tag = "2")]
    pub artifact_backend: i32,
    #[prost(string, tag = "3")]
    pub wasmtime_version: String,
    #[prost(string, tag = "4")]
    pub wasmtime_distribution_version: String,
    #[prost(int32, tag = "5")]
    pub compile_profile_schema_version: i32,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactTarget {
    #[prost(enumeration = "ArtifactFormat", tag = "1")]
    pub format: i32,
    #[prost(string, optional, tag = "2")]
    pub operating_system: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub architecture: Option<String>,
    #[prost(int32, optional, tag = "4")]
    pub pointer_width: Option<i32>,
    #[prost(string, optional, tag = "5")]
    pub cpu_feature_profile: Option<String>,
    #[prost(message, repeated, tag = "6")]
    pub variants: Vec<ArtifactVariant>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactVariant {
    #[prost(string, repeated, tag = "1")]
    pub aot_compatibility_profile_ids: Vec<String>,
    #[prost(string, tag = "2")]
    pub sha256: String,
    #[prost(int64, tag = "3")]
    pub size_bytes: i64,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawAbiMetadata {
    #[prost(int32, tag = "1")]
    pub version: i32,
    #[prost(message, repeated, tag = "2")]
    pub exports: Vec<RawExport>,
    #[prost(message, repeated, tag = "3")]
    pub imports: Vec<RawImportDeclaration>,
    #[prost(string, optional, tag = "4")]
    pub memory_export: Option<String>,
    #[prost(enumeration = "CoreWasmFeature", repeated, tag = "5")]
    pub required_features: Vec<i32>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawExport {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(enumeration = "RawExportKind", tag = "2")]
    pub kind: i32,
    #[prost(message, optional, tag = "3")]
    pub signature: Option<RawFunctionSignature>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawImportDeclaration {
    #[prost(string, tag = "1")]
    pub module: String,
    #[prost(string, tag = "2")]
    pub name: String,
    #[prost(message, optional, tag = "3")]
    pub signature: Option<RawFunctionSignature>,
}

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawFunctionSignature {
    #[prost(enumeration = "RawValueType", repeated, tag = "1")]
    pub parameters: Vec<i32>,
    #[prost(enumeration = "RawValueType", repeated, tag = "2")]
    pub results: Vec<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionModel {
    CoreWasm = 0,
    ComponentModel = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InvocationProtocol {
    WasmlineService = 0,
    ComponentExport = 1,
    RawExport = 2,
}

/// Matches the Kotlin enum order: PULLEY, CRANELIFT.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EngineKind {
    Pulley = 0,
    Cranelift = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ArtifactFormat {
    RawWasm = 0,
    Cwasm = 1,
    Pwasm = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RawValueType {
    I32 = 0,
    I64 = 1,
    F32 = 2,
    F64 = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RawExportKind {
    Function = 0,
    Memory = 1,
    Global = 2,
    Table = 3,
    Unknown = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ::prost::Enumeration)]
#[repr(i32)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoreWasmFeature {
    MultiValue = 0,
    I64 = 1,
    Simd = 2,
    Threads = 3,
    BulkMemory = 4,
    ReferenceTypes = 5,
}

impl EngineKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EngineKind::Cranelift => "CRANELIFT",
            EngineKind::Pulley => "PULLEY",
        }
    }
}

impl ArtifactFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            ArtifactFormat::RawWasm => "RAW_WASM",
            ArtifactFormat::Cwasm => "CWASM",
            ArtifactFormat::Pwasm => "PWASM",
        }
    }
}
