use serde::{Deserialize, Serialize};

pub const FROZEN_DESCRIPTOR: &str = "wasmline-aot-v1;component-model=y;collector=drc;gc=y;gc-support=y;reference-types=y;function-references=y;exceptions=y;threads=n;simd=n;relaxed-simd=n;concurrency-support=y;max-wasm-stack=524288;memory-guard-size=0;signals-based-traps=n;opt-level=0;cranelift-debug-verifier=n";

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
