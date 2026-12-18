use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use wasmparser::{Encoding, ExternalKind, Imports, Parser, Payload, TypeRef, Validator, WasmFeatures};

#[derive(Debug, Error)]
pub enum WasmError {
    #[error("{0}")]
    Message(String),
}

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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSectionInfo {
    pub name: String,
    pub size_bytes: u64,
    pub offset: u64,
    pub preview: String,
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
pub struct AnalysisReport {
    pub wasm: WasmAnalysis,
    pub size: SizeAnalysis,
    pub artifacts: Vec<ArtifactSizeEntry>,
}

fn section_name(id: u8, encoding: Encoding) -> String {
    if encoding == Encoding::Component {
        return match id {
            0 => "custom".into(),
            1 => "component-type".into(),
            2 => "component-import".into(),
            3 => "core-module".into(),
            4 => "component-instance".into(),
            5 => "component-alias".into(),
            6 => "component-export".into(),
            7 => "component-start".into(),
            8 => "component-canonical".into(),
            9 => "core-type".into(),
            10 => "core-instance".into(),
            11 => "core-alias".into(),
            _ => format!("component-section-{id}"),
        };
    }
    match id {
        0 => "custom",
        1 => "type",
        2 => "import",
        3 => "function",
        4 => "table",
        5 => "memory",
        6 => "global",
        7 => "export",
        8 => "start",
        9 => "element",
        10 => "code",
        11 => "data",
        12 => "data-count",
        13 => "tag",
        _ => "unknown",
    }
    .to_string()
}

fn type_ref_label(ty: TypeRef) -> String {
    match ty {
        TypeRef::Func(index) | TypeRef::FuncExact(index) => format!("func(type={index})"),
        TypeRef::Table(table) => format!("table({:?})", table),
        TypeRef::Memory(memory) => format!("memory(initial={}, max={:?}, memory64={})", memory.initial, memory.maximum, memory.memory64),
        TypeRef::Global(global) => format!("global({:?})", global),
        TypeRef::Tag(tag) => format!("tag({:?})", tag),
    }
}

fn external_kind_label(kind: ExternalKind) -> String {
    match kind {
        ExternalKind::Func => "function",
        ExternalKind::Table => "table",
        ExternalKind::Memory => "memory",
        ExternalKind::Global => "global",
        ExternalKind::Tag => "tag",
        _ => "unknown",
    }
    .to_string()
}

fn read_leb_u32(bytes: &[u8], offset: &mut usize) -> Option<u32> {
    let mut result = 0u32;
    let mut shift = 0;
    while *offset < bytes.len() && shift <= 35 {
        let byte = bytes[*offset];
        *offset += 1;
        result |= ((byte & 0x7f) as u32) << shift;
        if byte & 0x80 == 0 {
            return Some(result);
        }
        shift += 7;
    }
    None
}

fn parse_name_section(bytes: &[u8]) -> BTreeMap<u32, String> {
    let mut names = BTreeMap::new();
    let mut offset = 0usize;
    while offset + 2 <= bytes.len() {
        let id = bytes[offset];
        offset += 1;
        let Some(size) = read_leb_u32(bytes, &mut offset) else {
            break;
        };
        let end = (offset as usize).saturating_add(size as usize).min(bytes.len());
        if id == 1 {
            let subsection = &bytes[offset..end];
            let mut cursor = 0usize;
            if let Some(count) = read_leb_u32(subsection, &mut cursor) {
                for _ in 0..count {
                    let Some(index) = read_leb_u32(subsection, &mut cursor) else {
                        break;
                    };
                    let Some(length) = read_leb_u32(subsection, &mut cursor) else {
                        break;
                    };
                    let start = cursor;
                    let finish = (cursor + length as usize).min(subsection.len());
                    if start <= finish {
                        if let Ok(name) = std::str::from_utf8(&subsection[start..finish]) {
                            names.insert(index, name.to_string());
                        }
                    }
                    cursor = finish;
                }
            }
        }
        offset = end;
    }
    names
}

fn note_feature(features: &mut BTreeSet<String>, debug: &str) {
    let simd_tokens = [
        "V128", "I8x16", "I16x8", "I32x4", "I64x2", "F32x4", "F64x2", "V128Const", "V128Load",
        "V128Store",
    ];
    if simd_tokens.iter().any(|token| debug.contains(token)) {
        features.insert("simd".into());
    }
    if debug.contains("Atomic") || debug.contains("memory.atomic") {
        features.insert("threads".into());
    }
    if debug.contains("MemoryCopy")
        || debug.contains("MemoryFill")
        || debug.contains("MemoryInit")
        || debug.contains("DataDrop")
        || debug.contains("TableCopy")
        || debug.contains("TableInit")
        || debug.contains("ElemDrop")
    {
        features.insert("bulk-memory".into());
    }
    if debug.contains("ReturnCall") {
        features.insert("tail-call".into());
    }
    if debug.contains("RefNull")
        || debug.contains("RefIsNull")
        || debug.contains("RefFunc")
        || debug.contains("TableGet")
        || debug.contains("TableSet")
        || debug.contains("TableGrow")
        || debug.contains("TableFill")
    {
        features.insert("reference-types".into());
    }
    if debug.contains("StructNew")
        || debug.contains("StructGet")
        || debug.contains("StructSet")
        || debug.contains("ArrayNew")
        || debug.contains("ArrayGet")
        || debug.contains("ArraySet")
        || debug.contains("RefCast")
        || debug.contains("RefTest")
        || debug.contains("BrOnCast")
        || debug.contains("AnyConvert")
        || debug.contains("ExternConvert")
        || debug.contains("RefI31")
    {
        features.insert("gc".into());
    }
    if debug.contains("TryTable") || debug.contains("Throw") || debug.contains("Catch") {
        features.insert("exceptions".into());
    }
    if debug.contains("I32Extend8S")
        || debug.contains("I32Extend16S")
        || debug.contains("I64Extend8S")
        || debug.contains("I64Extend16S")
        || debug.contains("I64Extend32S")
    {
        features.insert("sign-extension".into());
    }
}

pub fn analyze_wasm(bytes: &[u8]) -> Result<WasmAnalysis, WasmError> {
    if bytes.len() < 8 || &bytes[0..4] != b"\0asm" {
        return Err(WasmError::Message(
            "not a WebAssembly binary: missing \\0asm magic".into(),
        ));
    }
    let sha256 = hex::encode(Sha256::digest(bytes));
    let file_size = bytes.len() as u64;
    let mut encoding = Encoding::Module;
    let mut encoding_label = "module".to_string();
    let mut version = 0u16;
    let mut kind = "core-module".to_string();
    let mut valid = true;
    let mut validation_error = None;

    let mut raw_sections: Vec<(u8, String, u64, u64, Option<u32>)> = Vec::new();
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut function_sizes: Vec<(u32, u64, u64, u64)> = Vec::new();
    let mut custom_sections = Vec::new();
    let mut features = BTreeSet::new();
    let mut type_count = 0u32;
    let mut function_count = 0u32;
    let mut memory_count = 0u32;
    let mut table_count = 0u32;
    let mut global_count = 0u32;
    let mut data_segment_count = 0u32;
    let mut data_bytes = 0u64;
    let mut name_section_bytes = 0u64;
    let mut function_names: BTreeMap<u32, String> = BTreeMap::new();
    let mut strings = BTreeSet::new();
    let mut code_index = 0u32;

    let mut collect = |payload: &Payload<'_>| -> Result<(), wasmparser::BinaryReaderError> {
        if let Some((id, range)) = payload.as_section() {
            let start = range.start;
            let size = range.end.saturating_sub(range.start);
            let (name, count) = match payload {
                Payload::TypeSection(reader) => (section_name(id, Encoding::Module), Some(reader.count())),
                Payload::ImportSection(reader) => ("import".to_string(), Some(reader.count())),
                Payload::FunctionSection(reader) => ("function".into(), Some(reader.count())),
                Payload::TableSection(reader) => ("table".into(), Some(reader.count())),
                Payload::MemorySection(reader) => ("memory".into(), Some(reader.count())),
                Payload::GlobalSection(reader) => ("global".into(), Some(reader.count())),
                Payload::ExportSection(reader) => ("export".into(), Some(reader.count())),
                Payload::CustomSection(c) => (format!("custom:{}", c.name()), Some(1)),
                Payload::CodeSectionStart { count, .. } => ("code".into(), Some(*count)),
                Payload::DataSection(reader) => ("data".into(), Some(reader.count())),
                Payload::ElementSection(reader) => ("element".into(), Some(reader.count())),
                _ => (section_name(id, encoding), None),
            };
            raw_sections.push((id, name, start, size, count));
        }
        match payload {
            Payload::Version { encoding: payload_encoding, num, .. } => {
                encoding = *payload_encoding;
                encoding_label = if encoding == Encoding::Component { "component".into() } else { "module".into() };
                version = *num;
                if encoding == Encoding::Component {
                    kind = "component".into();
                    features.insert("component-model".into());
                }
            }
            Payload::TypeSection(reader) => {
                type_count = reader.count();
                for rec_group in reader.clone() {
                    let _ = rec_group?;
                }
            }
            Payload::ImportSection(reader) => {
                for group in reader.clone() {
                    match group? {
                        Imports::Single(_, import) => imports.push(ImportInfo {
                            module: import.module.to_string(),
                            name: import.name.to_string(),
                            kind: type_ref_label(import.ty).split('(').next().unwrap_or("unknown").to_string(),
                            type_desc: type_ref_label(import.ty),
                        }),
                        Imports::Compact1 { module, items } => {
                            for item in items {
                                let item = item?;
                                imports.push(ImportInfo {
                                    module: module.to_string(),
                                    name: item.name.to_string(),
                                    kind: type_ref_label(item.ty).split('(').next().unwrap_or("unknown").to_string(),
                                    type_desc: type_ref_label(item.ty),
                                });
                            }
                        }
                        Imports::Compact2 { module, ty, names } => {
                            for name in names {
                                let name = name?;
                                imports.push(ImportInfo {
                                    module: module.to_string(),
                                    name: name.to_string(),
                                    kind: type_ref_label(ty).split('(').next().unwrap_or("unknown").to_string(),
                                    type_desc: type_ref_label(ty),
                                });
                            }
                        }
                    }
                }
            }
            Payload::FunctionSection(reader) => {
                function_count = reader.count();
            }
            Payload::MemorySection(reader) => {
                memory_count = reader.count();
                if memory_count > 1 {
                    features.insert("multi-memory".into());
                }
                for memory in reader.clone() {
                    let memory = memory?;
                    if memory.memory64 {
                        features.insert("memory64".into());
                    }
                }
            }
            Payload::TableSection(reader) => {
                table_count = reader.count();
            }
            Payload::GlobalSection(reader) => {
                global_count = reader.count();
            }
            Payload::ExportSection(reader) => {
                for export in reader.clone() {
                    let export = export?;
                    strings.insert(export.name.to_string());
                    exports.push(ExportInfo {
                        name: export.name.to_string(),
                        kind: external_kind_label(export.kind),
                        index: export.index,
                    });
                }
            }
            Payload::DataSection(reader) => {
                data_segment_count = reader.count();
                for data in reader.clone() {
                    let data = data?;
                    data_bytes = data_bytes.saturating_add(data.data.len() as u64);
                }
            }
            Payload::CodeSectionStart { count, .. } => {
                if function_count == 0 {
                    function_count = *count;
                }
            }
            Payload::CodeSectionEntry(body) => {
                let range = body.range();
                let size = range.end.saturating_sub(range.start);
                let mut instruction_count = 0u64;
                if let Ok(mut ops) = body.get_operators_reader() {
                    while !ops.eof() {
                        match ops.read() {
                            Ok(op) => {
                                instruction_count += 1;
                                let debug = format!("{op:?}");
                                note_feature(&mut features, &debug);
                            }
                            Err(_) => break,
                        }
                    }
                }
                function_sizes.push((code_index, size, instruction_count, range.start));
                code_index += 1;
            }
            Payload::CustomSection(reader) => {
                let name = reader.name().to_string();
                let data = reader.data();
                let preview = data
                    .iter()
                    .take(64)
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                custom_sections.push(CustomSectionInfo {
                    name: name.clone(),
                    size_bytes: data.len() as u64,
                    offset: reader.data_offset(),
                    preview,
                });
                if name == "name" {
                    name_section_bytes = data.len() as u64;
                    function_names = parse_name_section(data);
                }
            }
            _ => {}
        }
        Ok(())
    };

    let mut payload_iter = Parser::new(0).parse_all(bytes);
    for payload in &mut payload_iter {
        match payload {
            Ok(payload) => {
                if let Err(error) = collect(&payload) {
                    validation_error = Some(error.to_string());
                    valid = false;
                    break;
                }
            }
            Err(error) => {
                validation_error = Some(error.to_string());
                valid = false;
                break;
            }
        }
    }

    if valid && validation_error.is_none() {
        let mut validator = Validator::new_with_features(WasmFeatures::default());
        if let Err(error) = validator.validate_all(bytes) {
            valid = false;
            validation_error = Some(error.to_string());
        }
    }

    let mut sections = raw_sections
        .into_iter()
        .map(|(id, name, offset, size_bytes, item_count)| SectionInfo {
            id,
            name,
            offset,
            size_bytes,
            percentage: if file_size > 0 { size_bytes as f64 * 100.0 / file_size as f64 } else { 0.0 },
            item_count,
        })
        .collect::<Vec<_>>();
    sections.sort_by_key(|section| section.offset);

    let code_bytes = sections
        .iter()
        .filter(|section| section.id == 10 || section.name == "code" || section.name == "core-code")
        .map(|section| section.size_bytes)
        .sum::<u64>();

    let total_function_bytes = function_sizes.iter().map(|(_, size, _, _)| *size).sum::<u64>().max(1);
    let mut functions = function_sizes
        .into_iter()
        .map(|(index, size, instruction_count, _)| FunctionInfo {
            index,
            name: function_names.get(&index).cloned().unwrap_or_else(|| format!("func_{index}")),
            size_bytes: size,
            percentage: size as f64 * 100.0 / total_function_bytes as f64,
            instruction_count,
        })
        .collect::<Vec<_>>();
    functions.sort_by_key(|function| function.index);

    Ok(WasmAnalysis {
        sha256,
        file_size,
        kind,
        encoding: encoding_label,
        version,
        valid,
        validation_error,
        sections,
        imports,
        exports,
        functions,
        custom_sections,
        features: features.into_iter().collect(),
        type_count,
        function_count,
        memory_count,
        table_count,
        global_count,
        data_segment_count,
        data_bytes,
        code_bytes,
        name_section_bytes,
        strings: strings.into_iter().collect(),
    })
}

pub fn build_size_analysis(wasm: &WasmAnalysis) -> SizeAnalysis {
    let mut section_sizes = wasm
        .sections
        .iter()
        .map(|section| SectionSizeBreakdown {
            name: section.name.clone(),
            id: section.id,
            bytes: section.size_bytes,
            percentage: section.percentage,
            item_count: section.item_count,
        })
        .collect::<Vec<_>>();
    section_sizes.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));

    let mut function_sizes = wasm
        .functions
        .iter()
        .map(|function| FunctionSizeBreakdown {
            index: function.index,
            name: function.name.clone(),
            bytes: function.size_bytes,
            percentage: function.percentage,
            instruction_count: function.instruction_count,
        })
        .collect::<Vec<_>>();
    function_sizes.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.index.cmp(&b.index)));

    let section_bytes = wasm.sections.iter().map(|section| section.size_bytes).sum();
    let custom_section_bytes = wasm
        .sections
        .iter()
        .filter(|section| section.id == 0 || section.name.starts_with("custom"))
        .map(|section| section.size_bytes)
        .sum();
    SizeAnalysis {
        total_bytes: wasm.file_size,
        section_bytes,
        custom_section_bytes,
        name_section_bytes: wasm.name_section_bytes,
        data_bytes: wasm.data_bytes,
        code_bytes: wasm.code_bytes,
        sections: section_sizes.clone(),
        functions: function_sizes.clone(),
        top_sections: section_sizes.into_iter().take(12).collect(),
        top_functions: function_sizes.into_iter().take(25).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_minimal_module() {
        let wat_like = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // header
            0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f, // type: () -> i32
            0x03, 0x02, 0x01, 0x00, // function
            0x07, 0x05, 0x01, 0x01, 0x66, 0x00, 0x00, // export "f" func 0
            0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b, // code: i32.const 42; end
        ];
        let analysis = analyze_wasm(&wasm_padded(&wat_like)).unwrap();
        assert_eq!(analysis.kind, "core-module");
        assert!(analysis.valid, "{:?}", analysis.validation_error);
        assert_eq!(analysis.function_count, 1);
        assert_eq!(analysis.exports.len(), 1);
        assert_eq!(analysis.functions[0].name, "func_0");
        assert!(!analysis.sections.is_empty());
    }

    fn wasm_padded(bytes: &[u8]) -> Vec<u8> {
        bytes.to_vec()
    }
}
