use std::collections::BTreeSet;

use crate::compiler::AotCompileOptions;

use super::{PreflightDiagnostic, WasmAnalysis};

/// Evaluates a parsed Wasm module or component against frozen wasmline AOT compile options
/// and common runtime contract pitfalls before starting an AOT build.
pub fn preflight_check(
    analysis: &WasmAnalysis,
    options: &AotCompileOptions,
) -> Vec<PreflightDiagnostic> {
    let mut diagnostics = Vec::new();
    let features: BTreeSet<&str> = analysis.features.iter().map(String::as_str).collect();

    if !analysis.valid {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "INVALID_WASM".into(),
            message: "WebAssembly binary failed structural validation".into(),
            detail: analysis.validation_error.clone(),
        });
    }

    if features.contains("simd") && !options.simd {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "UNSUPPORTED_SIMD".into(),
            message: "Module uses SIMD instructions, which are disabled by frozen wasmline AOT options (simd=n)".into(),
            detail: Some("Recompile your Wasm source with SIMD disabled (e.g. -C target-feature=-simd128) for compatibility.".into()),
        });
    }

    if features.contains("relaxed-simd") && !options.relaxed_simd {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "UNSUPPORTED_RELAXED_SIMD".into(),
            message: "Module uses Relaxed SIMD instructions, which are disabled (relaxed-simd=n)".into(),
            detail: None,
        });
    }

    if features.contains("threads") && !options.threads {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "UNSUPPORTED_THREADS".into(),
            message: "Module uses WebAssembly atomic/threads instructions, which are disabled (threads=n)".into(),
            detail: Some("Disable atomics/bulk-threads when targeting wasmline AOT.".into()),
        });
    }

    if features.contains("gc") && !options.gc {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "UNSUPPORTED_GC".into(),
            message: "Module uses WebAssembly GC instructions, which are disabled in compile options".into(),
            detail: None,
        });
    }

    if features.contains("exceptions") && !options.exceptions {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "UNSUPPORTED_EXCEPTIONS".into(),
            message: "Module uses WebAssembly exception-handling instructions, which are disabled".into(),
            detail: None,
        });
    }

    if features.contains("memory64") {
        diagnostics.push(PreflightDiagnostic {
            level: "warning".into(),
            code: "MEMORY64_DETECTED".into(),
            message: "Module declares a 64-bit linear memory (memory64)".into(),
            detail: Some("Verify host runtime and target profiles support memory64 before publishing.".into()),
        });
    }

    if analysis.kind == "component" && !options.component_model {
        diagnostics.push(PreflightDiagnostic {
            level: "error".into(),
            code: "COMPONENT_MODEL_DISABLED".into(),
            message: "Component Model binary detected, but component-model compilation is disabled".into(),
            detail: None,
        });
    }

    if analysis.exports.is_empty() && analysis.kind == "core-module" {
        diagnostics.push(PreflightDiagnostic {
            level: "warning".into(),
            code: "NO_EXPORTS".into(),
            message: "Core module declares no exports".into(),
            detail: Some("Runtime contracts (WASMLINE_SERVICE / RAW_EXPORT) require exported entry points.".into()),
        });
    }

    let custom_bytes: u64 = analysis.custom_sections.iter().map(|s| s.size_bytes).sum();
    if analysis.file_size > 16 * 1024 && custom_bytes * 100 >= analysis.file_size * 30 {
        let pct = (custom_bytes as f64 * 100.0) / (analysis.file_size as f64);
        diagnostics.push(PreflightDiagnostic {
            level: "warning".into(),
            code: "LARGE_CUSTOM_SECTIONS".into(),
            message: format!(
                "Custom/debug sections account for {pct:.1}% of the binary ({custom_bytes} bytes)"
            ),
            detail: Some(
                "Consider stripping DWARF/name sections (wasm-strip / wasm-opt -Oz) to reduce plugin distribution size."
                    .into(),
            ),
        });
    }

    if !diagnostics.iter().any(|d| d.level == "error") {
        diagnostics.insert(
            0,
            PreflightDiagnostic {
                level: "pass".into(),
                code: "AOT_COMPATIBLE".into(),
                message: "Binary passed pre-flight checks against frozen wasmline AOT compile options".into(),
                detail: Some(format!(
                    "Kind: {} · {} functions · {} exports",
                    analysis.kind,
                    analysis.functions.len(),
                    analysis.exports.len()
                )),
            },
        );
    }

    diagnostics
}

/// Derives `RawAbiMetadata` from a parsed Core Wasm analysis for `RAW_EXPORT` manifests.
pub fn build_raw_abi_metadata(analysis: &WasmAnalysis) -> wasmline_ui_proto::RawAbiMetadata {
    use wasmline_ui_proto::{
        CoreWasmFeature, RawAbiMetadata, RawExport, RawExportKind, RawImportDeclaration,
    };

    let exports = analysis
        .exports
        .iter()
        .map(|exp| {
            let kind = match exp.kind.as_str() {
                "function" => RawExportKind::Function as i32,
                "memory" => RawExportKind::Memory as i32,
                "global" => RawExportKind::Global as i32,
                "table" => RawExportKind::Table as i32,
                _ => RawExportKind::Unknown as i32,
            };
            RawExport {
                name: exp.name.clone(),
                kind,
                signature: None,
            }
        })
        .collect();

    let imports = analysis
        .imports
        .iter()
        .map(|imp| RawImportDeclaration {
            module: imp.module.clone(),
            name: imp.name.clone(),
            signature: None,
        })
        .collect();

    let memory_export = analysis
        .exports
        .iter()
        .find(|exp| exp.kind == "memory")
        .map(|exp| exp.name.clone());

    let mut required_features = Vec::new();
    for feat in &analysis.features {
        let mapped = match feat.as_str() {
            "simd" | "relaxed-simd" => Some(CoreWasmFeature::Simd as i32),
            "threads" => Some(CoreWasmFeature::Threads as i32),
            "bulk-memory" => Some(CoreWasmFeature::BulkMemory as i32),
            "reference-types" => Some(CoreWasmFeature::ReferenceTypes as i32),
            _ => None,
        };
        if let Some(code) = mapped {
            if !required_features.contains(&code) {
                required_features.push(code);
            }
        }
    }

    RawAbiMetadata {
        version: 1,
        exports,
        imports,
        memory_export,
        required_features,
    }
}
