use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionInfo {
    pub id: u8,
    pub name: String,
    pub offset: u64,
    pub size_bytes: u64,
    pub percentage: f64,
    pub item_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportInfo {
    pub module: String,
    pub name: String,
    pub kind: String,
    pub type_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportInfo {
    pub name: String,
    pub kind: String,
    pub index: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionInfo {
    pub index: u32,
    pub name: String,
    pub size_bytes: u64,
    pub percentage: f64,
    pub instruction_count: u64,
    #[serde(default)]
    pub calls: Vec<u32>,
    #[serde(default)]
    pub called_by_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSectionInfo {
    pub name: String,
    pub size_bytes: u64,
    pub offset: u64,
    pub preview: String,
    #[serde(default)]
    pub text_preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WasmAnalysis {
    pub sha256: String,
    pub file_size: u64,
    pub kind: String,
    pub encoding: String,
    pub version: u16,
    pub valid: bool,
    pub validation_error: Option<String>,
    pub sections: Vec<SectionInfo>,
    pub imports: Vec<ImportInfo>,
    pub exports: Vec<ExportInfo>,
    pub functions: Vec<FunctionInfo>,
    pub custom_sections: Vec<CustomSectionInfo>,
    pub features: Vec<String>,
    pub type_count: u32,
    pub function_count: u32,
    pub memory_count: u32,
    pub table_count: u32,
    pub global_count: u32,
    pub data_segment_count: u32,
    pub data_bytes: u64,
    pub code_bytes: u64,
    pub name_section_bytes: u64,
    pub strings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionSizeBreakdown {
    pub name: String,
    pub id: u8,
    pub bytes: u64,
    pub percentage: f64,
    pub item_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionSizeBreakdown {
    pub index: u32,
    pub name: String,
    pub bytes: u64,
    pub percentage: f64,
    pub instruction_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeAnalysis {
    pub total_bytes: u64,
    pub section_bytes: u64,
    pub custom_section_bytes: u64,
    pub name_section_bytes: u64,
    pub data_bytes: u64,
    pub code_bytes: u64,
    pub sections: Vec<SectionSizeBreakdown>,
    pub functions: Vec<FunctionSizeBreakdown>,
    pub top_sections: Vec<SectionSizeBreakdown>,
    pub top_functions: Vec<FunctionSizeBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactSizeEntry {
    pub sha256: String,
    pub size_bytes: u64,
    pub format: String,
    pub backend: Option<String>,
    pub profile_id: Option<String>,
    pub target: Option<String>,
    pub relative_path: Option<String>,
    pub ratio_to_input: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightDiagnostic {
    pub level: String,
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisassembledInstruction {
    pub offset: u64,
    pub text: String,
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionDisassembly {
    pub index: u32,
    pub name: String,
    pub size_bytes: u64,
    pub instruction_count: u64,
    pub truncated: bool,
    pub locals: Vec<String>,
    pub calls: Vec<u32>,
    pub callers: Vec<u32>,
    pub instructions: Vec<DisassembledInstruction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleDisassembly {
    pub total_functions: usize,
    pub offset: usize,
    pub limit: usize,
    pub total_instructions: u64,
    pub truncated: bool,
    pub functions: Vec<FunctionDisassembly>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisReport {
    pub wasm: WasmAnalysis,
    pub size: SizeAnalysis,
    pub artifacts: Vec<ArtifactSizeEntry>,
    #[serde(default)]
    pub diagnostics: Vec<PreflightDiagnostic>,
}
