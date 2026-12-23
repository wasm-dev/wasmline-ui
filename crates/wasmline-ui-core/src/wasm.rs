//! Stable analysis/report API with parsing, name decoding and size aggregation separated.

mod analyze;
mod disasm;
mod model;
mod names;
mod preflight;
mod size;

pub use analyze::analyze_wasm;
pub use disasm::{disassemble_function, disassemble_module, render_disassembly_text};
pub use model::*;
pub use preflight::{build_raw_abi_metadata, preflight_check};
pub use size::build_size_analysis;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum WasmError {
    #[error("{0}")]
    Message(String),
}

/// Checks the same header boundary used by uploads, build execution and analysis.
pub fn is_wasm_binary(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && &bytes[..4] == b"\0asm"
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

    #[test]
    fn wasm_header_check_preserves_eight_byte_minimum() {
        assert!(!is_wasm_binary(b"\0asm"));
        assert!(!is_wasm_binary(b"not wasm"));
        assert!(is_wasm_binary(b"\0asm\x01\0\0\0"));
    }

    #[test]
    fn overlong_custom_name_value_returns_analysis_without_panicking() {
        let bytes = [
            0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
            0, 15, 4, b'n', b'a', b'm', b'e',
            1, 8, 1, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0,
        ];
        let analysis = analyze_wasm(&bytes).unwrap();
        assert_eq!(analysis.custom_sections[0].name, "name");
        assert!(analysis.functions.is_empty());
    }

    #[test]
    fn size_report_retains_sorting_and_public_field_names() {
        let mut wasm = analyze_wasm(b"\0asm\x01\0\0\0").unwrap();
        wasm.sections = vec![
            SectionInfo { id: 0, name: "custom:z".into(), offset: 8, size_bytes: 5, percentage: 10.0, item_count: None },
            SectionInfo { id: 1, name: "type".into(), offset: 13, size_bytes: 12, percentage: 24.0, item_count: Some(1) },
        ];
        let report = build_size_analysis(&wasm);
        assert_eq!(report.sections[0].name, "type");
        assert_eq!(report.section_bytes, 17);
        assert_eq!(report.custom_section_bytes, 5);
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["sectionBytes"], 17);
        assert_eq!(json["topSections"][0]["itemCount"], 1);
    }

    #[test]
    fn imported_functions_shift_name_section_indices_correctly() {
        // Module with 1 imported func (index 0) and 1 defined func (index 1) named "my_defined" in name section.
        let module: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: 1 type () -> ()
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            // Import section: "env"."log" func type 0 (global func index 0)
            0x02, 0x0b, 0x01, 0x03, b'e', b'n', b'v', 0x03, b'l', b'o', b'g', 0x00, 0x00,
            // Function section: 1 defined func type 0 (global func index 1)
            0x03, 0x02, 0x01, 0x00,
            // Export section: "run" func 1
            0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x01,
            // Code section: calls func 0, end
            0x0a, 0x06, 0x01, 0x04, 0x00, 0x10, 0x00, 0x0b,
            // Custom "name" section: subsection 1 maps func 1 -> "my_defined"
            0x00, 0x14, 0x04, b'n', b'a', b'm', b'e',
            0x01, 0x0d, 0x01, 0x01, 0x0a,
            b'm', b'y', b'_', b'd', b'e', b'f', b'i', b'n', b'e', b'd',
        ];
        let analysis = analyze_wasm(&module).unwrap();
        assert!(analysis.valid, "{:?}", analysis.validation_error);
        assert_eq!(analysis.functions.len(), 1);
        assert_eq!(analysis.functions[0].index, 1);
        assert_eq!(analysis.functions[0].name, "my_defined");
        assert_eq!(analysis.functions[0].calls, vec![0]);

        let disasm = disassemble_function(&module, 1, 100).unwrap();
        assert_eq!(disasm.name, "my_defined");
        assert_eq!(disasm.calls, vec![0]);
        assert!(disasm.instructions.iter().any(|i| i.text.contains("Call")));

        let all = disassemble_module(&module, 0, 50, 100, 1000).unwrap();
        assert_eq!(all.total_functions, 1);
        assert_eq!(all.functions.len(), 1);
        assert_eq!(all.functions[0].index, 1);
        assert_eq!(all.functions[0].name, "my_defined");
        let text = render_disassembly_text(&all, Some("deadbeef"));
        assert!(text.contains("(func $my_defined (;1;)"));
        assert!(text.contains(";; sha256: deadbeef"));
    }

    #[test]
    fn extracts_data_section_strings_and_runs_preflight_and_diff() {
        let module_a: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00,
            0x05, 0x03, 0x01, 0x00, 0x01, // memory 1 page
            0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00,
            0x0a, 0x04, 0x01, 0x02, 0x00, 0x0b, // nop/end
            // Data section: active segment at offset 0 containing "hello_wasmline\0"
            0x0b, 0x15, 0x01, 0x00, 0x41, 0x00, 0x0b, 0x0f,
            b'h', b'e', b'l', b'l', b'o', b'_', b'w', b'a', b's', b'm', b'l', b'i', b'n', b'e', 0x00,
        ];
        let a = analyze_wasm(&module_a).unwrap();
        assert!(a.valid, "{:?}", a.validation_error);
        assert!(a.strings.iter().any(|s| s == "hello_wasmline"));

        let diags = preflight_check(&a, &crate::compiler::AotCompileOptions::default());
        assert_eq!(diags[0].level, "pass");
        assert_eq!(diags[0].code, "AOT_COMPATIBLE");

        // Trigger SIMD error diagnostic via mutated analysis
        let mut simd_a = a.clone();
        simd_a.features.push("simd".into());
        let simd_diags = preflight_check(&simd_a, &crate::compiler::AotCompileOptions::default());
        assert!(simd_diags.iter().any(|d| d.level == "error" && d.code == "UNSUPPORTED_SIMD"));

        // Diff identical vs modified
        let mut b = a.clone();
        b.file_size += 128;
        b.functions[0].size_bytes += 64;
        let diff = crate::diff::diff_wasm_analyses(&a, &b);
        assert_eq!(diff.file_size.delta, 128);
        assert_eq!(diff.changed_function_count, 1);
        assert_eq!(diff.functions[0].status, "grown");
    }

    #[test]
    fn raw_abi_metadata_extracts_exports_and_memory() {
        let module: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00,
            0x05, 0x03, 0x01, 0x00, 0x01,
            0x07, 0x10, 0x02,
            0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0x00,
            0x03, b'r', b'u', b'n', 0x00, 0x00,
            0x0a, 0x04, 0x01, 0x02, 0x00, 0x0b,
        ];
        let a = analyze_wasm(&module).unwrap();
        let raw_abi = build_raw_abi_metadata(&a);
        assert_eq!(raw_abi.memory_export.as_deref(), Some("memory"));
        assert_eq!(raw_abi.exports.len(), 2);
    }
}
