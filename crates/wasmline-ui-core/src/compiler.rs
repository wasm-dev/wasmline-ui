//! Frozen compile options and compiler process operations retain their original public paths.

mod options;
mod process;

pub use options::{AotCompileOptions, FROZEN_DESCRIPTOR};
pub use process::{compile, detect_build_host, parse_wasmtime_version, verify_compiler};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CompilerError {
    #[error("{0}")]
    Message(String),
    #[error("failed to run compiler: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_matches_frozen_profile() {
        assert_eq!(AotCompileOptions::default().canonical_descriptor(), FROZEN_DESCRIPTOR);
    }

    #[test]
    fn arguments_match_wasmline_cli_contract() {
        let args = AotCompileOptions::default().compiler_arguments("in.wasm", "out.cwasm", "x86_64-unknown-linux-gnu");
        assert_eq!(args, vec![
            "compile", "in.wasm", "-o", "out.cwasm", "--target", "x86_64-unknown-linux-gnu",
            "-W", "component-model=y", "-C", "collector=drc", "-W", "gc=y",
            "-W", "gc-support=y", "-W", "reference-types=y", "-W", "function-references=y",
            "-W", "exceptions=y", "-W", "threads=n", "-W", "simd=n", "-W", "relaxed-simd=n",
            "-W", "concurrency-support=y", "-W", "max-wasm-stack=524288",
            "-O", "memory-guard-size=0", "-O", "signals-based-traps=n", "-O", "opt-level=0",
            "-C", "cranelift-debug-verifier=no",
        ]);
    }

    #[test]
    fn parses_wasmtime_version() {
        assert_eq!(parse_wasmtime_version("wasmtime 50.0.1"), Some("50.0.1".into()));
        assert_eq!(parse_wasmtime_version("wasmtime-cli 50.0.1"), None);
    }
}
