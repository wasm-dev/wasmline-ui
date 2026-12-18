use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const FROZEN_DESCRIPTOR: &str = "wasmline-aot-v1;component-model=y;collector=drc;gc=y;gc-support=y;reference-types=y;function-references=y;exceptions=y;threads=n;simd=n;relaxed-simd=n;concurrency-support=y;max-wasm-stack=524288;memory-guard-size=0;signals-based-traps=n;opt-level=0;cranelift-debug-verifier=n";

#[derive(Debug, Error)]
pub enum CompilerError {
    #[error("{0}")]
    Message(String),
    #[error("failed to run compiler: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AotCompileOptions {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_true")]
    pub component_model: bool,
    #[serde(default = "default_collector")]
    pub collector: String,
    #[serde(default = "default_true")]
    pub gc: bool,
    #[serde(default = "default_true")]
    pub gc_support: bool,
    #[serde(default = "default_true")]
    pub reference_types: bool,
    #[serde(default = "default_true")]
    pub function_references: bool,
    #[serde(default = "default_true")]
    pub exceptions: bool,
    #[serde(default)]
    pub threads: bool,
    #[serde(default)]
    pub simd: bool,
    #[serde(default)]
    pub relaxed_simd: bool,
    #[serde(default = "default_true")]
    pub concurrency_support: bool,
    #[serde(default = "default_max_wasm_stack")]
    pub max_wasm_stack: u64,
    #[serde(default)]
    pub memory_guard_size: u64,
    #[serde(default)]
    pub signals_based_traps: bool,
    #[serde(default)]
    pub optimization_level: u32,
    #[serde(default)]
    pub cranelift_debug_verifier: bool,
}

fn default_schema_version() -> u32 {
    1
}
fn default_true() -> bool {
    true
}
fn default_collector() -> String {
    "drc".into()
}
fn default_max_wasm_stack() -> u64 {
    512 * 1024
}

impl Default for AotCompileOptions {
    fn default() -> Self {
        Self {
            schema_version: 1,
            component_model: true,
            collector: "drc".into(),
            gc: true,
            gc_support: true,
            reference_types: true,
            function_references: true,
            exceptions: true,
            threads: false,
            simd: false,
            relaxed_simd: false,
            concurrency_support: true,
            max_wasm_stack: 512 * 1024,
            memory_guard_size: 0,
            signals_based_traps: false,
            optimization_level: 0,
            cranelift_debug_verifier: false,
        }
    }
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "y"
    } else {
        "n"
    }
}

impl AotCompileOptions {
    pub fn canonical_descriptor(&self) -> String {
        [
            format!("wasmline-aot-v{}", self.schema_version),
            format!("component-model={}", yes_no(self.component_model)),
            format!("collector={}", self.collector),
            format!("gc={}", yes_no(self.gc)),
            format!("gc-support={}", yes_no(self.gc_support)),
            format!("reference-types={}", yes_no(self.reference_types)),
            format!("function-references={}", yes_no(self.function_references)),
            format!("exceptions={}", yes_no(self.exceptions)),
            format!("threads={}", yes_no(self.threads)),
            format!("simd={}", yes_no(self.simd)),
            format!("relaxed-simd={}", yes_no(self.relaxed_simd)),
            format!("concurrency-support={}", yes_no(self.concurrency_support)),
            format!("max-wasm-stack={}", self.max_wasm_stack),
            format!("memory-guard-size={}", self.memory_guard_size),
            format!("signals-based-traps={}", yes_no(self.signals_based_traps)),
            format!("opt-level={}", self.optimization_level),
            format!(
                "cranelift-debug-verifier={}",
                yes_no(self.cranelift_debug_verifier)
            ),
        ]
        .join(";")
    }

    pub fn compiler_arguments(
        &self,
        input_file: &str,
        output_file: &str,
        normalized_target: &str,
    ) -> Vec<String> {
        let mut args = vec![
            "compile".to_string(),
            input_file.to_string(),
            "-o".to_string(),
            output_file.to_string(),
            "--target".to_string(),
            normalized_target.to_string(),
            "-W".to_string(),
            format!("component-model={}", yes_no(self.component_model)),
            "-C".to_string(),
            format!("collector={}", self.collector),
            "-W".to_string(),
            format!("gc={}", yes_no(self.gc)),
            "-W".to_string(),
            format!("gc-support={}", yes_no(self.gc_support)),
            "-W".to_string(),
            format!("reference-types={}", yes_no(self.reference_types)),
            "-W".to_string(),
            format!(
                "function-references={}",
                yes_no(self.function_references)
            ),
            "-W".to_string(),
            format!("exceptions={}", yes_no(self.exceptions)),
            "-W".to_string(),
            format!("threads={}", yes_no(self.threads)),
            "-W".to_string(),
            format!("simd={}", yes_no(self.simd)),
            "-W".to_string(),
            format!("relaxed-simd={}", yes_no(self.relaxed_simd)),
            "-W".to_string(),
            format!("concurrency-support={}", yes_no(self.concurrency_support)),
            "-W".to_string(),
            format!("max-wasm-stack={}", self.max_wasm_stack),
            "-O".to_string(),
            format!("memory-guard-size={}", self.memory_guard_size),
            "-O".to_string(),
            format!(
                "signals-based-traps={}",
                yes_no(self.signals_based_traps)
            ),
            "-O".to_string(),
            format!("opt-level={}", self.optimization_level),
            "-C".to_string(),
            format!(
                "cranelift-debug-verifier={}",
                if self.cranelift_debug_verifier { "yes" } else { "no" }
            ),
        ];
        args.shrink_to_fit();
        args
    }
}

pub fn parse_wasmtime_version(output: &str) -> Option<String> {
    let regex = regex::Regex::new(r"(?i)(?:^|\s)wasmtime\s+(\d+\.\d+\.\d+)(?:\s|$)").unwrap();
    regex
        .captures(output)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
}

pub fn verify_compiler(executable: &Path, expected_version: &str) -> Result<(), CompilerError> {
    if !executable.is_file() {
        return Err(CompilerError::Message(format!(
            "Wasmtime compiler does not exist: {}",
            executable.display()
        )));
    }
    let version = Command::new(executable).arg("--version").output()?;
    let stdout = String::from_utf8_lossy(&version.stdout);
    let stderr = String::from_utf8_lossy(&version.stderr);
    let combined = format!("{stdout}\n{stderr}");
    let detected = parse_wasmtime_version(&combined).ok_or_else(|| {
        CompilerError::Message(format!(
            "unable to parse Wasmtime version from {}",
            executable.display()
        ))
    })?;
    if version.status.code() != Some(0) || detected != expected_version {
        return Err(CompilerError::Message(format!(
            "AOT compiler does not report Wasmtime {expected_version}: {}",
            executable.display()
        )));
    }
    let capability = Command::new(executable)
        .args(["compile", "--help"])
        .output()?;
    if capability.status.code() != Some(0) {
        return Err(CompilerError::Message(format!(
            "AOT compiler does not provide the compile subcommand: {}",
            executable.display()
        )));
    }
    Ok(())
}

pub fn compile(
    executable: &Path,
    input_file: &Path,
    output_file: &Path,
    normalized_target: &str,
    options: &AotCompileOptions,
) -> Result<(), CompilerError> {
    if !input_file.is_file() {
        return Err(CompilerError::Message(format!(
            "AOT input does not exist or is empty: {}",
            input_file.display()
        )));
    }
    if let Some(parent) = output_file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if output_file.exists() {
        std::fs::remove_file(output_file)?;
    }
    let args = options.compiler_arguments(
        &input_file.to_string_lossy(),
        &output_file.to_string_lossy(),
        normalized_target,
    );
    let result = Command::new(executable).args(&args).output()?;
    if result.status.code() != Some(0) {
        let detail = format!(
            "{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        return Err(CompilerError::Message(format!(
            "Wasmtime compile failed for {normalized_target} with exit code {:?}: {}",
            result.status.code(),
            detail.trim()
        )));
    }
    let meta = std::fs::metadata(output_file)?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(CompilerError::Message(format!(
            "Wasmtime completed without producing AOT output: {}",
            output_file.display()
        )));
    }
    Ok(())
}

pub fn detect_build_host() -> String {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x86_64",
        "aarch64" => "aarch64",
        other => other,
    };
    let os = match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        "android" => "android",
        "ios" => "ios",
        other => other,
    };
    format!("{arch}-{os}")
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
        assert_eq!(args[0], "compile");
        assert!(args.windows(2).any(|pair| pair == ["--target", "x86_64-unknown-linux-gnu"]));
        assert!(args.windows(2).any(|pair| pair == ["-W", "component-model=y"]));
    }

    #[test]
    fn parses_wasmtime_version() {
        assert_eq!(parse_wasmtime_version("wasmtime 50.0.1"), Some("50.0.1".into()));
        assert_eq!(parse_wasmtime_version("wasmtime-cli 50.0.1"), None);
    }
}
