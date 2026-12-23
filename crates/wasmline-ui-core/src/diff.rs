use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::wasm::WasmAnalysis;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ByteDelta {
    pub left: u64,
    pub right: u64,
    pub delta: i64,
    pub delta_percent: Option<f64>,
}

impl ByteDelta {
    pub fn from_pair(left: u64, right: u64) -> Self {
        let delta = right as i64 - left as i64;
        let delta_percent = if left > 0 {
            Some((delta as f64 / left as f64) * 100.0)
        } else {
            None
        };
        Self {
            left,
            right,
            delta,
            delta_percent,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionDelta {
    pub name: String,
    pub left_bytes: u64,
    pub right_bytes: u64,
    pub delta_bytes: i64,
    pub delta_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunctionDelta {
    pub name: String,
    pub status: String, // "added" | "removed" | "grown" | "shrunk" | "unchanged"
    pub left_bytes: u64,
    pub right_bytes: u64,
    pub delta_bytes: i64,
    pub left_instructions: u64,
    pub right_instructions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetDiff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WasmDiffReport {
    pub left_sha256: String,
    pub right_sha256: String,
    pub left_kind: String,
    pub right_kind: String,
    pub file_size: ByteDelta,
    pub code_bytes: ByteDelta,
    pub data_bytes: ByteDelta,
    pub custom_section_bytes: ByteDelta,
    pub name_section_bytes: ByteDelta,
    pub function_count: ByteDelta,
    pub sections: Vec<SectionDelta>,
    pub functions: Vec<FunctionDelta>,
    pub added_function_count: usize,
    pub removed_function_count: usize,
    pub changed_function_count: usize,
    pub imports: SetDiff,
    pub exports: SetDiff,
    pub features: SetDiff,
}

fn diff_sets(left: &BTreeSet<String>, right: &BTreeSet<String>) -> SetDiff {
    SetDiff {
        added: right.difference(left).cloned().collect(),
        removed: left.difference(right).cloned().collect(),
    }
}

/// Computes a deterministic structural & size diff between two Wasm analyses.
pub fn diff_wasm_analyses(left: &WasmAnalysis, right: &WasmAnalysis) -> WasmDiffReport {
    let left_custom: u64 = left.custom_sections.iter().map(|s| s.size_bytes).sum();
    let right_custom: u64 = right.custom_sections.iter().map(|s| s.size_bytes).sum();

    // Aggregate sections by name (some binaries have multiple custom sections with distinct names).
    let mut left_secs: BTreeMap<String, u64> = BTreeMap::new();
    for s in &left.sections {
        *left_secs.entry(s.name.clone()).or_insert(0) += s.size_bytes;
    }
    let mut right_secs: BTreeMap<String, u64> = BTreeMap::new();
    for s in &right.sections {
        *right_secs.entry(s.name.clone()).or_insert(0) += s.size_bytes;
    }
    let all_sec_names: BTreeSet<String> = left_secs
        .keys()
        .chain(right_secs.keys())
        .cloned()
        .collect();
    let mut sections: Vec<SectionDelta> = all_sec_names
        .into_iter()
        .map(|name| {
            let l = left_secs.get(&name).copied().unwrap_or(0);
            let r = right_secs.get(&name).copied().unwrap_or(0);
            let delta = r as i64 - l as i64;
            let delta_percent = if l > 0 {
                Some((delta as f64 / l as f64) * 100.0)
            } else {
                None
            };
            SectionDelta {
                name,
                left_bytes: l,
                right_bytes: r,
                delta_bytes: delta,
                delta_percent,
            }
        })
        .collect();
    sections.sort_by(|a, b| {
        b.delta_bytes
            .abs()
            .cmp(&a.delta_bytes.abs())
            .then_with(|| a.name.cmp(&b.name))
    });

    // Aggregate functions by name (falling back cleanly if duplicate names occur).
    let mut left_funcs: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for f in &left.functions {
        let entry = left_funcs.entry(f.name.clone()).or_insert((0, 0));
        entry.0 += f.size_bytes;
        entry.1 += f.instruction_count;
    }
    let mut right_funcs: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for f in &right.functions {
        let entry = right_funcs.entry(f.name.clone()).or_insert((0, 0));
        entry.0 += f.size_bytes;
        entry.1 += f.instruction_count;
    }
    let all_func_names: BTreeSet<String> = left_funcs
        .keys()
        .chain(right_funcs.keys())
        .cloned()
        .collect();

    let mut added_function_count = 0usize;
    let mut removed_function_count = 0usize;
    let mut changed_function_count = 0usize;
    let mut all_func_deltas = Vec::new();

    for name in all_func_names {
        let left_val = left_funcs.get(&name).copied();
        let right_val = right_funcs.get(&name).copied();
        match (left_val, right_val) {
            (None, Some((rb, ri))) => {
                added_function_count += 1;
                all_func_deltas.push(FunctionDelta {
                    name,
                    status: "added".into(),
                    left_bytes: 0,
                    right_bytes: rb,
                    delta_bytes: rb as i64,
                    left_instructions: 0,
                    right_instructions: ri,
                });
            }
            (Some((lb, li)), None) => {
                removed_function_count += 1;
                all_func_deltas.push(FunctionDelta {
                    name,
                    status: "removed".into(),
                    left_bytes: lb,
                    right_bytes: 0,
                    delta_bytes: -(lb as i64),
                    left_instructions: li,
                    right_instructions: 0,
                });
            }
            (Some((lb, li)), Some((rb, ri))) => {
                let delta = rb as i64 - lb as i64;
                if delta != 0 || li != ri {
                    changed_function_count += 1;
                    let status = if delta > 0 {
                        "grown"
                    } else if delta < 0 {
                        "shrunk"
                    } else {
                        "unchanged"
                    };
                    all_func_deltas.push(FunctionDelta {
                        name,
                        status: status.into(),
                        left_bytes: lb,
                        right_bytes: rb,
                        delta_bytes: delta,
                        left_instructions: li,
                        right_instructions: ri,
                    });
                }
            }
            (None, None) => {}
        }
    }
    all_func_deltas.sort_by(|a, b| {
        b.delta_bytes
            .abs()
            .cmp(&a.delta_bytes.abs())
            .then_with(|| a.name.cmp(&b.name))
    });
    all_func_deltas.truncate(100);

    let left_imports: BTreeSet<String> = left
        .imports
        .iter()
        .map(|i| format!("{}.{} ({})", i.module, i.name, i.kind))
        .collect();
    let right_imports: BTreeSet<String> = right
        .imports
        .iter()
        .map(|i| format!("{}.{} ({})", i.module, i.name, i.kind))
        .collect();

    let left_exports: BTreeSet<String> = left
        .exports
        .iter()
        .map(|e| format!("{} ({})", e.name, e.kind))
        .collect();
    let right_exports: BTreeSet<String> = right
        .exports
        .iter()
        .map(|e| format!("{} ({})", e.name, e.kind))
        .collect();

    let left_features: BTreeSet<String> = left.features.iter().cloned().collect();
    let right_features: BTreeSet<String> = right.features.iter().cloned().collect();

    WasmDiffReport {
        left_sha256: left.sha256.clone(),
        right_sha256: right.sha256.clone(),
        left_kind: left.kind.clone(),
        right_kind: right.kind.clone(),
        file_size: ByteDelta::from_pair(left.file_size, right.file_size),
        code_bytes: ByteDelta::from_pair(left.code_bytes, right.code_bytes),
        data_bytes: ByteDelta::from_pair(left.data_bytes, right.data_bytes),
        custom_section_bytes: ByteDelta::from_pair(left_custom, right_custom),
        name_section_bytes: ByteDelta::from_pair(left.name_section_bytes, right.name_section_bytes),
        function_count: ByteDelta::from_pair(
            left.functions.len() as u64,
            right.functions.len() as u64,
        ),
        sections,
        functions: all_func_deltas,
        added_function_count,
        removed_function_count,
        changed_function_count,
        imports: diff_sets(&left_imports, &right_imports),
        exports: diff_sets(&left_exports, &right_exports),
        features: diff_sets(&left_features, &right_features),
    }
}
