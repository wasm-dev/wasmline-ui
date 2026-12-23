use std::collections::{BTreeMap, BTreeSet};

use wasmparser::{Encoding, Imports, Operator, Parser, Payload, TypeRef};

use super::names::parse_name_section;
use super::{is_wasm_binary, DisassembledInstruction, FunctionDisassembly, WasmError};

fn format_operator(op: &Operator<'_>) -> String {
    format!("{op:?}")
}

fn depth_delta(op: &Operator<'_>) -> (usize, usize) {
    // Returns (pre_dedent, post_indent)
    match op {
        Operator::Block { .. }
        | Operator::Loop { .. }
        | Operator::If { .. }
        | Operator::Try { .. }
        | Operator::TryTable { .. } => (0, 1),
        Operator::Else | Operator::Catch { .. } | Operator::CatchAll => (1, 1),
        Operator::End => (1, 0),
        _ => (0, 0),
    }
}

/// Disassembles a single function body identified by its global function index (for core modules)
/// or sequential component function index (matching `WasmAnalysis::functions[..].index`).
pub fn disassemble_function(
    bytes: &[u8],
    target_index: u32,
    max_ops: usize,
) -> Result<FunctionDisassembly, WasmError> {
    if !is_wasm_binary(bytes) {
        return Err(WasmError::Message(
            "not a WebAssembly binary: missing \\0asm magic".into(),
        ));
    }

    let max_ops = max_ops.clamp(1, 20_000);
    let mut top_encoding_set = false;
    let mut is_component = false;
    let mut scope_imported_counts: Vec<u32> = vec![0];
    let mut scope_local_indices: Vec<u32> = vec![0];
    let mut scope_ordinals: Vec<usize> = vec![0];
    let mut next_ordinal = 0usize;
    let mut component_seq = 0u32;

    let mut function_names: BTreeMap<u32, String> = BTreeMap::new();
    let mut callers: BTreeSet<u32> = BTreeSet::new();

    struct MatchedBody {
        size_bytes: u64,
        instruction_count: u64,
        truncated: bool,
        locals: Vec<String>,
        calls: Vec<u32>,
        instructions: Vec<DisassembledInstruction>,
        module_ordinal: usize,
        raw_index: u32,
    }

    let mut matched: Option<MatchedBody> = None;

    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|err| WasmError::Message(err.to_string()))?;
        match payload {
            Payload::Version { encoding, .. } => {
                if !top_encoding_set {
                    top_encoding_set = true;
                    is_component = encoding == Encoding::Component;
                } else {
                    next_ordinal += 1;
                    scope_imported_counts.push(0);
                    scope_local_indices.push(0);
                    scope_ordinals.push(next_ordinal);
                }
            }
            Payload::End(_) => {
                if scope_imported_counts.len() > 1 {
                    scope_imported_counts.pop();
                    scope_local_indices.pop();
                    scope_ordinals.pop();
                }
            }
            Payload::ImportSection(reader) => {
                let imported = scope_imported_counts.last_mut().unwrap();
                for group in reader {
                    match group.map_err(|err| WasmError::Message(err.to_string()))? {
                        Imports::Single(_, import) => {
                            if matches!(import.ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                                *imported = imported.saturating_add(1);
                            }
                        }
                        Imports::Compact1 { items, .. } => {
                            for item in items {
                                let item = item.map_err(|err| WasmError::Message(err.to_string()))?;
                                if matches!(item.ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                                    *imported = imported.saturating_add(1);
                                }
                            }
                        }
                        Imports::Compact2 { ty, names, .. } => {
                            if matches!(ty, TypeRef::Func(_) | TypeRef::FuncExact(_)) {
                                for name in names {
                                    let _ = name.map_err(|err| WasmError::Message(err.to_string()))?;
                                    *imported = imported.saturating_add(1);
                                }
                            }
                        }
                    }
                }
            }
            Payload::CodeSectionEntry(body) => {
                let imported = *scope_imported_counts.last().unwrap();
                let local_slot = scope_local_indices.last_mut().unwrap();
                let ordinal = *scope_ordinals.last().unwrap();
                let global_idx = imported.saturating_add(*local_slot);
                *local_slot = local_slot.saturating_add(1);

                let display_idx = if is_component && ordinal > 0 {
                    let seq = component_seq;
                    component_seq = component_seq.saturating_add(1);
                    seq
                } else {
                    global_idx
                };

                if display_idx == target_index {
                    let range = body.range();
                    let size_bytes = range.end.saturating_sub(range.start);
                    let mut locals = Vec::new();
                    if let Ok(local_reader) = body.get_locals_reader() {
                        for local in local_reader.into_iter().flatten() {
                            locals.push(format!("{} × {:?}", local.0, local.1));
                        }
                    }

                    let mut instructions = Vec::new();
                    let mut calls = BTreeSet::new();
                    let mut instruction_count = 0u64;
                    let mut truncated = false;
                    let mut depth = 0usize;

                    if let Ok(mut ops) = body.get_operators_reader() {
                        while !ops.eof() {
                            let offset = ops.original_position();
                            match ops.read() {
                                Ok(op) => {
                                    instruction_count += 1;
                                    if let Operator::Call { function_index }
                                    | Operator::ReturnCall { function_index } = op
                                    {
                                        calls.insert(function_index);
                                    }
                                    let (pre_dedent, post_indent) = depth_delta(&op);
                                    depth = depth.saturating_sub(pre_dedent);
                                    if instructions.len() < max_ops {
                                        instructions.push(DisassembledInstruction {
                                            offset,
                                            text: format_operator(&op),
                                            depth,
                                        });
                                    } else {
                                        truncated = true;
                                    }
                                    depth = depth.saturating_add(post_indent);
                                }
                                Err(_) => break,
                            }
                        }
                    }

                    matched = Some(MatchedBody {
                        size_bytes,
                        instruction_count,
                        truncated,
                        locals,
                        calls: calls.into_iter().collect(),
                        instructions,
                        module_ordinal: ordinal,
                        raw_index: global_idx,
                    });
                } else if !is_component {
                    if let Ok(mut ops) = body.get_operators_reader() {
                        while !ops.eof() {
                            if let Ok(
                                Operator::Call { function_index }
                                | Operator::ReturnCall { function_index },
                            ) = ops.read()
                            {
                                if function_index == target_index {
                                    callers.insert(global_idx);
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            Payload::CustomSection(reader) if reader.name() == "name" => {
                let parsed = parse_name_section(reader.data());
                if !is_component || *scope_ordinals.last().unwrap() == 0 {
                    function_names.extend(parsed);
                } else if let Some(ref m) = matched {
                    if m.module_ordinal == *scope_ordinals.last().unwrap() {
                        if let Some(found) = parsed.get(&m.raw_index) {
                            function_names.insert(target_index, format!("m{}::{found}", m.module_ordinal));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let body = matched.ok_or_else(|| {
        WasmError::Message(format!("function index {target_index} not found in Wasm binary"))
    })?;

    let name = function_names
        .get(&target_index)
        .cloned()
        .unwrap_or_else(|| {
            if is_component && body.module_ordinal > 0 {
                format!("m{}::func_{}", body.module_ordinal, body.raw_index)
            } else {
                format!("func_{}", body.raw_index)
            }
        });

    Ok(FunctionDisassembly {
        index: target_index,
        name,
        size_bytes: body.size_bytes,
        instruction_count: body.instruction_count,
        truncated: body.truncated,
        locals: body.locals,
        calls: body.calls,
        callers: callers.into_iter().collect(),
        instructions: body.instructions,
    })
}
