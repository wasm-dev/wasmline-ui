use std::path::Path;
use std::process::Command;

use super::{AotCompileOptions, CompilerError};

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
