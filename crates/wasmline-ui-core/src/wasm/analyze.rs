use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};
use wasmparser::{
    Encoding, ExternalKind, Imports, Operator, Parser, Payload, TypeRef, Validator, WasmFeatures,
};

use super::names::parse_name_section;
use super::{
    is_wasm_binary, CustomSectionInfo, ExportInfo, FunctionInfo, ImportInfo, SectionInfo,
    WasmAnalysis, WasmError,
};

const MAX_EXTRACTED_STRINGS: usize = 500;
const MIN_STRING_LEN: usize = 4;
const MAX_STRING_LEN: usize = 160;
const MAX_CUSTOM_TEXT_PREVIEW_BYTES: usize = 4096;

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
        TypeRef::Memory(memory) => format!(
            "memory(initial={}, max={:?}, memory64={})",
            memory.initial, memory.maximum, memory.memory64
        ),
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

fn note_operator(
    op: &Operator<'_>,
    features: &mut BTreeSet<String>,
    callees: &mut BTreeSet<u32>,
) {
    match op {
        Operator::Call { function_index } => {
            callees.insert(*function_index);
        }
        Operator::ReturnCall { function_index } => {
            callees.insert(*function_index);
            features.insert("tail-call".into());
        }
        Operator::ReturnCallIndirect { .. } | Operator::ReturnCallRef { .. } => {
            features.insert("tail-call".into());
        }
        Operator::MemoryCopy { .. }
        | Operator::MemoryFill { .. }
        | Operator::MemoryInit { .. }
        | Operator::DataDrop { .. }
        | Operator::TableCopy { .. }
        | Operator::TableInit { .. }
        | Operator::ElemDrop { .. } => {
            features.insert("bulk-memory".into());
        }
        Operator::RefNull { .. }
        | Operator::RefIsNull
        | Operator::RefFunc { .. }
        | Operator::TableGet { .. }
        | Operator::TableSet { .. }
        | Operator::TableGrow { .. }
        | Operator::TableFill { .. }
        | Operator::TableSize { .. } => {
            features.insert("reference-types".into());
        }
        Operator::StructNew { .. }
        | Operator::StructNewDefault { .. }
        | Operator::StructGet { .. }
        | Operator::StructGetS { .. }
        | Operator::StructGetU { .. }
        | Operator::StructSet { .. }
        | Operator::ArrayNew { .. }
        | Operator::ArrayNewDefault { .. }
        | Operator::ArrayNewFixed { .. }
        | Operator::ArrayNewData { .. }
        | Operator::ArrayNewElem { .. }
        | Operator::ArrayGet { .. }
        | Operator::ArrayGetS { .. }
        | Operator::ArrayGetU { .. }
        | Operator::ArraySet { .. }
        | Operator::ArrayLen
        | Operator::ArrayFill { .. }
        | Operator::ArrayCopy { .. }
        | Operator::ArrayInitData { .. }
        | Operator::ArrayInitElem { .. }
        | Operator::RefTestNonNull { .. }
        | Operator::RefTestNullable { .. }
        | Operator::RefCastNonNull { .. }
        | Operator::RefCastNullable { .. }
        | Operator::BrOnCast { .. }
        | Operator::BrOnCastFail { .. }
        | Operator::AnyConvertExtern
        | Operator::ExternConvertAny
        | Operator::RefI31
        | Operator::I31GetS
        | Operator::I31GetU => {
            features.insert("gc".into());
        }
        Operator::TryTable { .. }
        | Operator::Throw { .. }
        | Operator::ThrowRef
        | Operator::Try { .. }
        | Operator::Catch { .. }
        | Operator::Rethrow { .. }
        | Operator::Delegate { .. }
        | Operator::CatchAll => {
            features.insert("exceptions".into());
        }
        Operator::I32Extend8S
        | Operator::I32Extend16S
        | Operator::I64Extend8S
        | Operator::I64Extend16S
        | Operator::I64Extend32S => {
            features.insert("sign-extension".into());
        }
        Operator::MemoryAtomicNotify { .. }
        | Operator::MemoryAtomicWait32 { .. }
        | Operator::MemoryAtomicWait64 { .. }
        | Operator::AtomicFence { .. }
        | Operator::I32AtomicLoad { .. }
        | Operator::I64AtomicLoad { .. }
        | Operator::I32AtomicLoad8U { .. }
        | Operator::I32AtomicLoad16U { .. }
        | Operator::I64AtomicLoad8U { .. }
        | Operator::I64AtomicLoad16U { .. }
        | Operator::I64AtomicLoad32U { .. }
        | Operator::I32AtomicStore { .. }
        | Operator::I64AtomicStore { .. }
        | Operator::I32AtomicStore8 { .. }
        | Operator::I32AtomicStore16 { .. }
        | Operator::I64AtomicStore8 { .. }
        | Operator::I64AtomicStore16 { .. }
        | Operator::I64AtomicStore32 { .. }
        | Operator::I32AtomicRmwAdd { .. }
        | Operator::I64AtomicRmwAdd { .. }
        | Operator::I32AtomicRmw8AddU { .. }
        | Operator::I32AtomicRmw16AddU { .. }
        | Operator::I64AtomicRmw8AddU { .. }
        | Operator::I64AtomicRmw16AddU { .. }
        | Operator::I64AtomicRmw32AddU { .. }
        | Operator::I32AtomicRmwSub { .. }
        | Operator::I64AtomicRmwSub { .. }
        | Operator::I32AtomicRmw8SubU { .. }
        | Operator::I32AtomicRmw16SubU { .. }
        | Operator::I64AtomicRmw8SubU { .. }
        | Operator::I64AtomicRmw16SubU { .. }
        | Operator::I64AtomicRmw32SubU { .. }
        | Operator::I32AtomicRmwAnd { .. }
        | Operator::I64AtomicRmwAnd { .. }
        | Operator::I32AtomicRmw8AndU { .. }
        | Operator::I32AtomicRmw16AndU { .. }
        | Operator::I64AtomicRmw8AndU { .. }
        | Operator::I64AtomicRmw16AndU { .. }
        | Operator::I64AtomicRmw32AndU { .. }
        | Operator::I32AtomicRmwOr { .. }
        | Operator::I64AtomicRmwOr { .. }
        | Operator::I32AtomicRmw8OrU { .. }
        | Operator::I32AtomicRmw16OrU { .. }
        | Operator::I64AtomicRmw8OrU { .. }
        | Operator::I64AtomicRmw16OrU { .. }
        | Operator::I64AtomicRmw32OrU { .. }
        | Operator::I32AtomicRmwXor { .. }
        | Operator::I64AtomicRmwXor { .. }
        | Operator::I32AtomicRmw8XorU { .. }
        | Operator::I32AtomicRmw16XorU { .. }
        | Operator::I64AtomicRmw8XorU { .. }
        | Operator::I64AtomicRmw16XorU { .. }
        | Operator::I64AtomicRmw32XorU { .. }
        | Operator::I32AtomicRmwXchg { .. }
        | Operator::I64AtomicRmwXchg { .. }
        | Operator::I32AtomicRmw8XchgU { .. }
        | Operator::I32AtomicRmw16XchgU { .. }
        | Operator::I64AtomicRmw8XchgU { .. }
        | Operator::I64AtomicRmw16XchgU { .. }
        | Operator::I64AtomicRmw32XchgU { .. }
        | Operator::I32AtomicRmwCmpxchg { .. }
        | Operator::I64AtomicRmwCmpxchg { .. }
        | Operator::I32AtomicRmw8CmpxchgU { .. }
        | Operator::I32AtomicRmw16CmpxchgU { .. }
        | Operator::I64AtomicRmw8CmpxchgU { .. }
        | Operator::I64AtomicRmw16CmpxchgU { .. }
        | Operator::I64AtomicRmw32CmpxchgU { .. } => {
            features.insert("threads".into());
        }
        Operator::I8x16RelaxedSwizzle
        | Operator::I32x4RelaxedTruncF32x4S
        | Operator::I32x4RelaxedTruncF32x4U
        | Operator::I32x4RelaxedTruncF64x2SZero
        | Operator::I32x4RelaxedTruncF64x2UZero
        | Operator::F32x4RelaxedMadd
        | Operator::F32x4RelaxedNmadd
        | Operator::F64x2RelaxedMadd
        | Operator::F64x2RelaxedNmadd
        | Operator::I8x16RelaxedLaneselect
        | Operator::I16x8RelaxedLaneselect
        | Operator::I32x4RelaxedLaneselect
        | Operator::I64x2RelaxedLaneselect
        | Operator::F32x4RelaxedMin
        | Operator::F32x4RelaxedMax
        | Operator::F64x2RelaxedMin
        | Operator::F64x2RelaxedMax
        | Operator::I16x8RelaxedQ15mulrS
        | Operator::I16x8RelaxedDotI8x16I7x16S
        | Operator::I32x4RelaxedDotI8x16I7x16AddS => {
            features.insert("simd".into());
            features.insert("relaxed-simd".into());
        }
        Operator::V128Load { .. }
        | Operator::V128Load8x8S { .. }
        | Operator::V128Load8x8U { .. }
        | Operator::V128Load16x4S { .. }
        | Operator::V128Load16x4U { .. }
        | Operator::V128Load32x2S { .. }
        | Operator::V128Load32x2U { .. }
        | Operator::V128Load8Splat { .. }
        | Operator::V128Load16Splat { .. }
        | Operator::V128Load32Splat { .. }
        | Operator::V128Load64Splat { .. }
        | Operator::V128Load32Zero { .. }
        | Operator::V128Load64Zero { .. }
        | Operator::V128Store { .. }
        | Operator::V128Load8Lane { .. }
        | Operator::V128Load16Lane { .. }
        | Operator::V128Load32Lane { .. }
        | Operator::V128Load64Lane { .. }
        | Operator::V128Store8Lane { .. }
        | Operator::V128Store16Lane { .. }
        | Operator::V128Store32Lane { .. }
        | Operator::V128Store64Lane { .. }
        | Operator::V128Const { .. }
        | Operator::I8x16Shuffle { .. }
        | Operator::I8x16Swizzle
        | Operator::I8x16Splat
        | Operator::I16x8Splat
        | Operator::I32x4Splat
        | Operator::I64x2Splat
        | Operator::F32x4Splat
        | Operator::F64x2Splat
        | Operator::I8x16ExtractLaneS { .. }
        | Operator::I8x16ExtractLaneU { .. }
        | Operator::I8x16ReplaceLane { .. }
        | Operator::I16x8ExtractLaneS { .. }
        | Operator::I16x8ExtractLaneU { .. }
        | Operator::I16x8ReplaceLane { .. }
        | Operator::I32x4ExtractLane { .. }
        | Operator::I32x4ReplaceLane { .. }
        | Operator::I64x2ExtractLane { .. }
        | Operator::I64x2ReplaceLane { .. }
        | Operator::F32x4ExtractLane { .. }
        | Operator::F32x4ReplaceLane { .. }
        | Operator::F64x2ExtractLane { .. }
        | Operator::F64x2ReplaceLane { .. }
        | Operator::V128Not
        | Operator::V128And
        | Operator::V128AndNot
        | Operator::V128Or
        | Operator::V128Xor
        | Operator::V128Bitselect
        | Operator::V128AnyTrue
        | Operator::I8x16Add
        | Operator::I16x8Add
        | Operator::I32x4Add
        | Operator::I64x2Add
        | Operator::F32x4Add
        | Operator::F64x2Add
        | Operator::I8x16Sub
        | Operator::I16x8Sub
        | Operator::I32x4Sub
        | Operator::I64x2Sub
        | Operator::F32x4Sub
        | Operator::F64x2Sub
        | Operator::I16x8Mul
        | Operator::I32x4Mul
        | Operator::I64x2Mul
        | Operator::F32x4Mul
        | Operator::F64x2Mul => {
            features.insert("simd".into());
        }
        _ => {}
    }
}

fn extract_printable_strings(data: &[u8], out: &mut BTreeSet<String>) {
    if out.len() >= MAX_EXTRACTED_STRINGS {
        return;
    }
    let mut start: Option<usize> = None;
    for (idx, &byte) in data.iter().enumerate() {
        let printable = (0x20..=0x7e).contains(&byte) || byte == b'\t';
        if printable {
            if start.is_none() {
                start = Some(idx);
            }
        } else if let Some(s) = start.take() {
            push_string_slice(&data[s..idx], out);
            if out.len() >= MAX_EXTRACTED_STRINGS {
                return;
            }
        }
    }
    if let Some(s) = start {
        push_string_slice(&data[s..], out);
    }
}

fn push_string_slice(slice: &[u8], out: &mut BTreeSet<String>) {
    if slice.len() < MIN_STRING_LEN || out.len() >= MAX_EXTRACTED_STRINGS {
        return;
    }
    if let Ok(raw) = std::str::from_utf8(slice) {
        let trimmed = raw.trim();
        if trimmed.len() >= MIN_STRING_LEN
            && trimmed.chars().any(|ch| ch.is_ascii_alphanumeric())
        {
            let truncated: String = trimmed.chars().take(MAX_STRING_LEN).collect();
            out.insert(truncated);
        }
    }
}

fn custom_section_text_preview(data: &[u8]) -> Option<String> {
    if data.is_empty() {
        return None;
    }
    let slice = &data[..data.len().min(MAX_CUSTOM_TEXT_PREVIEW_BYTES)];
    let text = match std::str::from_utf8(slice) {
        Ok(valid) => valid.to_string(),
        Err(err) if err.valid_up_to() > 0 => {
            String::from_utf8_lossy(&slice[..err.valid_up_to()]).into_owned()
        }
        Err(_) => return None,
    };
    let printable_count = text
        .chars()
        .filter(|ch| !ch.is_control() || matches!(ch, '\n' | '\r' | '\t'))
        .count();
    let total_chars = text.chars().count().max(1);
    if printable_count * 10 >= total_chars * 8 {
        Some(text)
    } else {
        None
    }
}

struct ModuleScope {
    module_ordinal: usize,
    imported_func_count: u32,
    local_func_index: u32,
    function_names: BTreeMap<u32, String>,
    raw_functions: Vec<(u32, u64, u64, Vec<u32>)>,
}

impl ModuleScope {
    fn new(module_ordinal: usize) -> Self {
        Self {
            module_ordinal,
            imported_func_count: 0,
            local_func_index: 0,
            function_names: BTreeMap::new(),
            raw_functions: Vec::new(),
        }
    }
}

pub fn analyze_wasm(bytes: &[u8]) -> Result<WasmAnalysis, WasmError> {
    if !is_wasm_binary(bytes) {
        return Err(WasmError::Message(
            "not a WebAssembly binary: missing \\0asm magic".into(),
        ));
    }
    let sha256 = hex::encode(Sha256::digest(bytes));
    let file_size = bytes.len() as u64;
    let mut top_encoding_set = false;
    let mut encoding = Encoding::Module;
    let mut current_encoding = Encoding::Module;
    let mut encoding_label = "module".to_string();
    let mut version = 0u16;
    let mut kind = "core-module".to_string();
    let mut valid = true;
    let mut validation_error = None;

    let mut raw_sections: Vec<(u8, String, u64, u64, Option<u32>)> = Vec::new();
    let mut imports = Vec::new();
    let mut exports = Vec::new();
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
    let mut strings = BTreeSet::new();

    let mut next_module_ordinal = 0usize;
    let mut scope_stack: Vec<ModuleScope> = vec![ModuleScope::new(0)];
    let mut finished_scopes: Vec<ModuleScope> = Vec::new();

    let mut collect = |payload: &Payload<'_>| -> Result<(), wasmparser::BinaryReaderError> {
        if let Some((id, range)) = payload.as_section() {
            let start = range.start;
            let size = range.end.saturating_sub(range.start);
            let (name, count) = match payload {
                Payload::TypeSection(reader) => {
                    (section_name(id, Encoding::Module), Some(reader.count()))
                }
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
                _ => (section_name(id, current_encoding), None),
            };
            raw_sections.push((id, name, start, size, count));
        }
        match payload {
            Payload::Version {
                encoding: payload_encoding,
                num,
                ..
            } => {
                current_encoding = *payload_encoding;
                if !top_encoding_set {
                    top_encoding_set = true;
                    encoding = *payload_encoding;
                    encoding_label = if encoding == Encoding::Component {
                        "component".into()
                    } else {
                        "module".into()
                    };
                    version = *num;
                    if encoding == Encoding::Component {
                        kind = "component".into();
                        features.insert("component-model".into());
                    }
                } else {
                    next_module_ordinal += 1;
                    scope_stack.push(ModuleScope::new(next_module_ordinal));
                }
            }
            Payload::End(_) => {
                if scope_stack.len() > 1 {
                    if let Some(finished) = scope_stack.pop() {
                        finished_scopes.push(finished);
                    }
                    current_encoding = encoding;
                }
            }
            Payload::TypeSection(reader) => {
                type_count = type_count.saturating_add(reader.count());
                for rec_group in reader.clone() {
                    let _ = rec_group?;
                }
            }
            Payload::ImportSection(reader) => {
                let scope = scope_stack.last_mut().unwrap();
                for group in reader.clone() {
                    match group? {
                        Imports::Single(_, import) => {
                            if matches!(import.ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                                scope.imported_func_count =
                                    scope.imported_func_count.saturating_add(1);
                            }
                            imports.push(ImportInfo {
                                module: import.module.to_string(),
                                name: import.name.to_string(),
                                kind: type_ref_label(import.ty)
                                    .split('(')
                                    .next()
                                    .unwrap_or("unknown")
                                    .to_string(),
                                type_desc: type_ref_label(import.ty),
                            });
                        }
                        Imports::Compact1 { module, items } => {
                            for item in items {
                                let item = item?;
                                if matches!(item.ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                                    scope.imported_func_count =
                                        scope.imported_func_count.saturating_add(1);
                                }
                                imports.push(ImportInfo {
                                    module: module.to_string(),
                                    name: item.name.to_string(),
                                    kind: type_ref_label(item.ty)
                                        .split('(')
                                        .next()
                                        .unwrap_or("unknown")
                                        .to_string(),
                                    type_desc: type_ref_label(item.ty),
                                });
                            }
                        }
                        Imports::Compact2 { module, ty, names } => {
                            let is_func = matches!(ty, TypeRef::Func(_) | TypeRef::FuncExact(_));
                            for name in names {
                                let name = name?;
                                if is_func {
                                    scope.imported_func_count =
                                        scope.imported_func_count.saturating_add(1);
                                }
                                imports.push(ImportInfo {
                                    module: module.to_string(),
                                    name: name.to_string(),
                                    kind: type_ref_label(ty)
                                        .split('(')
                                        .next()
                                        .unwrap_or("unknown")
                                        .to_string(),
                                    type_desc: type_ref_label(ty),
                                });
                            }
                        }
                    }
                }
            }
            Payload::FunctionSection(reader) => {
                function_count = function_count.saturating_add(reader.count());
            }
            Payload::MemorySection(reader) => {
                let count = reader.count();
                memory_count = memory_count.saturating_add(count);
                if count > 1 {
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
                table_count = table_count.saturating_add(reader.count());
            }
            Payload::GlobalSection(reader) => {
                global_count = global_count.saturating_add(reader.count());
            }
            Payload::ExportSection(reader) => {
                for export in reader.clone() {
                    let export = export?;
                    if strings.len() < MAX_EXTRACTED_STRINGS {
                        strings.insert(export.name.to_string());
                    }
                    exports.push(ExportInfo {
                        name: export.name.to_string(),
                        kind: external_kind_label(export.kind),
                        index: export.index,
                    });
                }
            }
            Payload::DataSection(reader) => {
                data_segment_count = data_segment_count.saturating_add(reader.count());
                for data in reader.clone() {
                    let data = data?;
                    data_bytes = data_bytes.saturating_add(data.data.len() as u64);
                    extract_printable_strings(data.data, &mut strings);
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
                let mut callees = BTreeSet::new();
                if let Ok(mut ops) = body.get_operators_reader() {
                    while !ops.eof() {
                        match ops.read() {
                            Ok(op) => {
                                instruction_count += 1;
                                note_operator(&op, &mut features, &mut callees);
                            }
                            Err(_) => break,
                        }
                    }
                }
                let scope = scope_stack.last_mut().unwrap();
                let global_index = scope
                    .imported_func_count
                    .saturating_add(scope.local_func_index);
                scope.local_func_index = scope.local_func_index.saturating_add(1);
                scope.raw_functions.push((
                    global_index,
                    size,
                    instruction_count,
                    callees.into_iter().collect(),
                ));
            }
            Payload::CustomSection(reader) => {
                let name = reader.name().to_string();
                let data = reader.data();
                let preview = data
                    .iter()
                    .take(64)
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                let text_preview = custom_section_text_preview(data);
                custom_sections.push(CustomSectionInfo {
                    name: name.clone(),
                    size_bytes: data.len() as u64,
                    offset: reader.data_offset(),
                    preview,
                    text_preview,
                });
                if name == "name" {
                    name_section_bytes = name_section_bytes.saturating_add(data.len() as u64);
                    let parsed_names = parse_name_section(data);
                    if let Some(scope) = scope_stack.last_mut() {
                        scope.function_names.extend(parsed_names);
                    }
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

    while let Some(remaining) = scope_stack.pop() {
        finished_scopes.push(remaining);
    }
    finished_scopes.sort_by_key(|scope| scope.module_ordinal);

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
            percentage: if file_size > 0 {
                size_bytes as f64 * 100.0 / file_size as f64
            } else {
                0.0
            },
            item_count,
        })
        .collect::<Vec<_>>();
    sections.sort_by_key(|section| section.offset);

    let code_bytes = sections
        .iter()
        .filter(|section| section.id == 10 || section.name == "code" || section.name == "core-code")
        .map(|section| section.size_bytes)
        .sum::<u64>();

    let is_component = encoding == Encoding::Component;
    let total_function_bytes = finished_scopes
        .iter()
        .flat_map(|s| s.raw_functions.iter())
        .map(|(_, size, _, _)| *size)
        .sum::<u64>()
        .max(1);

    let mut functions = Vec::new();
    let mut caller_counts: BTreeMap<u32, u32> = BTreeMap::new();
    if !is_component {
        for scope in &finished_scopes {
            for (_, _, _, calls) in &scope.raw_functions {
                for &callee in calls {
                    *caller_counts.entry(callee).or_insert(0) += 1;
                }
            }
        }
    }

    let mut component_func_seq = 0u32;
    for scope in finished_scopes {
        let mut local_caller_counts: BTreeMap<u32, u32> = BTreeMap::new();
        if is_component {
            for (_, _, _, calls) in &scope.raw_functions {
                for &callee in calls {
                    *local_caller_counts.entry(callee).or_insert(0) += 1;
                }
            }
        }
        for (global_index, size, instruction_count, calls) in scope.raw_functions {
            let base_name = scope
                .function_names
                .get(&global_index)
                .cloned()
                .unwrap_or_else(|| format!("func_{global_index}"));
            let (display_index, name, called_by_count) = if is_component && scope.module_ordinal > 0 {
                let idx = component_func_seq;
                component_func_seq = component_func_seq.saturating_add(1);
                let count = local_caller_counts.get(&global_index).copied().unwrap_or(0);
                (idx, format!("m{}::{}", scope.module_ordinal, base_name), count)
            } else {
                let count = caller_counts.get(&global_index).copied().unwrap_or(0);
                (global_index, base_name, count)
            };
            functions.push(FunctionInfo {
                index: display_index,
                name,
                size_bytes: size,
                percentage: size as f64 * 100.0 / total_function_bytes as f64,
                instruction_count,
                calls,
                called_by_count,
            });
        }
    }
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
