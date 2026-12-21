//! Stable analysis/report API with parsing, name decoding and size aggregation separated.

mod analyze;
mod model;
mod names;
mod size;

pub use analyze::analyze_wasm;
pub use model::*;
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
}
