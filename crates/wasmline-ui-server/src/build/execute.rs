//! Compiler-unit execution and record assembly. Scheduling/status persistence live in lifecycle.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, bail, Result};
use futures_util::stream::{self, StreamExt};
use tokio::sync::Notify;
use wasmline_ui_core::aot::{artifact_extension, artifact_relative_path, create_targets, resolve_profiles, AotCompatibilityProfileSpec, TargetSpec};
use wasmline_ui_core::compiler::AotCompileOptions;
use wasmline_ui_core::EngineKind;
use wasmline_ui_proto::ArtifactFormat;

use crate::compiler_cache::ensure_compiler;
use crate::{db, storage};
use crate::state::AppState;
use super::lifecycle::append_log;
use super::record::aggregate_targets;
use super::{BuildRecord, BuildRequest, CompiledOutputRecord, CompilerProvenanceRecord, RuntimeContractRecord};

#[allow(clippy::too_many_arguments)]
async fn compile_cancellable(
    executable: &Path,
    input_file: &Path,
    output_file: &Path,
    normalized_target: &str,
    options: &AotCompileOptions,
    cancel: &Arc<AtomicBool>,
    cancel_notify: &Arc<Notify>,
    timeout_secs: u64,
) -> Result<bool> {
    if cancel.load(Ordering::SeqCst) {
        return Ok(false);
    }
    if !input_file.is_file() {
        bail!("AOT input does not exist or is empty: {}", input_file.display());
    }
    if let Some(parent) = output_file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if output_file.exists() {
        let _ = std::fs::remove_file(output_file);
    }
    let args = options.compiler_arguments(
        &input_file.to_string_lossy(),
        &output_file.to_string_lossy(),
        normalized_target,
    );
    let mut cmd = tokio::process::Command::new(executable);
    cmd.args(&args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    let child = cmd.spawn().map_err(|e| anyhow!("failed to spawn Wasmtime compiler: {e}"))?;

    let wait_fut = child.wait_with_output();
    tokio::pin!(wait_fut);
    let timeout = tokio::time::sleep(Duration::from_secs(timeout_secs.max(10)));
    tokio::pin!(timeout);

    let output = tokio::select! {
        res = &mut wait_fut => res.map_err(|e| anyhow!("waiting for Wasmtime compiler failed: {e}"))?,
        _ = cancel_notify.notified() => {
            let _ = std::fs::remove_file(output_file);
            return Ok(false);
        }
        _ = &mut timeout => {
            let _ = std::fs::remove_file(output_file);
            bail!("Wasmtime compile timed out after {timeout_secs}s for {normalized_target}");
        }
    };

    if cancel.load(Ordering::SeqCst) {
        let _ = std::fs::remove_file(output_file);
        return Ok(false);
    }
    if output.status.code() != Some(0) {
        let detail = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        bail!(
            "Wasmtime compile failed for {normalized_target} with exit code {:?}: {}",
            output.status.code(),
            detail.trim()
        );
    }
    let meta = std::fs::metadata(output_file)?;
    if !meta.is_file() || meta.len() == 0 {
        bail!(
            "Wasmtime completed without producing AOT output: {}",
            output_file.display()
        );
    }
    Ok(true)
}

fn parse_engine_kind(value: &str) -> Option<EngineKind> {
    match value.trim().to_ascii_uppercase().as_str() {
        "CRANELIFT" => Some(EngineKind::Cranelift),
        "PULLEY" => Some(EngineKind::Pulley),
        _ => None,
    }
}

pub(super) async fn execute_build(
    state: &AppState,
    job_id: &str,
    input_path: &Path,
    request: &BuildRequest,
    cancel: &Arc<AtomicBool>,
    cancel_notify: &Arc<Notify>,
) -> Result<BuildRecord> {
    let input_bytes = std::fs::read(input_path)?;
    if !wasmline_ui_core::wasm::is_wasm_binary(&input_bytes) {
        bail!("input is not a WebAssembly binary (missing \\0asm magic)");
    }
    let input_sha256 = storage::sha256_bytes(&input_bytes);
    let input_size = input_bytes.len() as u64;

    let execution_model = request
        .execution_model
        .clone()
        .unwrap_or_else(|| "CORE_WASM".into())
        .trim()
        .to_ascii_uppercase();
    let invocation_protocol = request
        .invocation_protocol
        .clone()
        .unwrap_or_else(|| {
            if execution_model == "COMPONENT_MODEL" {
                "COMPONENT_EXPORT".into()
            } else {
                "WASMLINE_SERVICE".into()
            }
        })
        .trim()
        .to_ascii_uppercase();
    match (execution_model.as_str(), invocation_protocol.as_str()) {
        ("CORE_WASM", "WASMLINE_SERVICE" | "RAW_EXPORT") => {}
        ("COMPONENT_MODEL", "WASMLINE_SERVICE" | "COMPONENT_EXPORT") => {}
        ("CORE_WASM" | "COMPONENT_MODEL", _) => {
            bail!("invocation protocol '{invocation_protocol}' is not valid for {execution_model}")
        }
        _ => bail!("unsupported execution model '{execution_model}'"),
    }

    let backends = request
        .backends
        .iter()
        .filter(|value| !value.trim().is_empty())
        .map(|value| {
            parse_engine_kind(value)
                .ok_or_else(|| anyhow!("unknown AOT backend '{value}'"))
        })
        .collect::<Result<BTreeSet<_>>>()?;

    let resolved = resolve_profiles(&state.lock, &request.generations, &backends)
        .map_err(|error| anyhow!("{error}"))?;
    if resolved.profiles.is_empty() {
        bail!("generation selection resolved to no AOT profile");
    }
    append_log(
        state,
        job_id,
        &format!(
            "[resolve] generations {:?}, profiles {}, backend filter {:?}",
            resolved.generations,
            resolved.profiles.len(),
            backends
        ),
    )
    .await;
    let options = AotCompileOptions::default();
    let descriptor = options.canonical_descriptor();
    for profile in &resolved.profiles {
        if profile.engine_configuration_profile != descriptor {
            bail!(
                "profile '{}' does not use the frozen Wasmline compile options",
                profile.id
            );
        }
    }
    let targets = create_targets(&request.targets).map_err(|error| anyhow!("{error}"))?;
    for target in &targets {
        if !resolved
            .profiles
            .iter()
            .any(|profile| profile.artifact_backend == target.artifact_backend)
        {
            bail!(
                "AOT target '{}' has no {:?} compatibility profile",
                target.requested_target,
                target.artifact_backend
            );
        }
    }
    if cancel.load(Ordering::SeqCst) {
        bail!("cancelled");
    }

    let build_host = state.config.build_host.clone();
    let auto_download = request.auto_download.unwrap_or(true);
    let mut compilers: HashMap<String, (PathBuf, wasmline_ui_core::aot::CompilerAsset)> = HashMap::new();
    let mut provenance = Vec::new();
    for profile in &resolved.profiles {
        let asset = wasmline_ui_core::aot::compiler_asset_for(&state.lock, &profile.id, &build_host)
            .ok_or_else(|| {
                anyhow!(
                    "profile '{}' ({:?}) has no compiler asset for build host '{}'",
                    profile.id,
                    profile.artifact_backend,
                    build_host
                )
            })?;
        append_log(
            state,
            job_id,
            &format!(
                "[compiler] {:?} {} asset {} ({})",
                profile.artifact_backend, profile.wasmtime_version, asset.archive_name, build_host
            ),
        )
        .await;
        let executable = ensure_compiler(state, &asset, auto_download).await.map_err(|error| {
            anyhow!("compiler for profile '{}': {error:#}", profile.id)
        })?;
        compilers.insert(profile.id.clone(), (executable, asset.clone()));
        provenance.push(CompilerProvenanceRecord {
            profile_id: profile.id.clone(),
            artifact_backend: profile.artifact_backend,
            wasmtime_version: profile.wasmtime_version.clone(),
            wasmtime_distribution_version: profile.wasmtime_distribution_version.clone(),
            build_host: asset.build_host.clone(),
            compiler_archive_sha256: asset.archive_sha256.clone(),
            compiler_executable_sha256: asset.executable_sha256.clone(),
        });
    }
    provenance.sort_by(|a, b| a.profile_id.cmp(&b.profile_id));
    if cancel.load(Ordering::SeqCst) {
        bail!("cancelled");
    }

    let mut units: Vec<(TargetSpec, AotCompatibilityProfileSpec)> = Vec::new();
    for target in &targets {
        for profile in &resolved.profiles {
            if profile.artifact_backend == target.artifact_backend {
                units.push((target.clone(), profile.clone()));
            }
        }
    }
    let max_parallel = request
        .max_parallel
        .unwrap_or_else(|| (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2) / 2).max(1))
        .clamp(1, 16);

    let job_work_dir = state.config.jobs_dir.join(job_id).join("units");
    std::fs::create_dir_all(&job_work_dir)?;

    #[allow(clippy::large_enum_variant)]
    enum UnitResult {
        Ok { index: usize, output: CompiledOutputRecord, bytes: Option<Vec<u8>> },
        Cancelled,
        Err(String),
    }

    let force_rebuild = request.force_rebuild.unwrap_or(false);
    let timeout_secs = state.config.compile_timeout_secs;
    let units_owned = units.clone();
    let futures = units_owned.into_iter().enumerate().map(|(index, (target, profile))| {
        let state = state.clone();
        let job_id = job_id.to_string();
        let input_path = input_path.to_path_buf();
        let input_sha = input_sha256.clone();
        let work_dir = job_work_dir.clone();
        let options = options.clone();
        let executable = compilers.get(&profile.id).unwrap().0.clone();
        let cancel = cancel.clone();
        let cancel_notify = cancel_notify.clone();
        async move {
            if cancel.load(Ordering::SeqCst) {
                return UnitResult::Cancelled;
            }
            if !force_rebuild {
                if let Ok(Some(cached)) = db::artifacts::find_cached_aot(
                    &state.pool,
                    &input_sha,
                    &target.normalized_target,
                    &profile.id,
                )
                .await
                {
                    if let Ok(disk_path) = storage::artifact_path(
                        &state.config,
                        &cached.relative_path,
                        &cached.sha256,
                        &cached.format,
                    ) {
                        if disk_path.is_file() {
                            if let Ok(actual_sha) = storage::sha256_file(&disk_path) {
                                if actual_sha == cached.sha256 {
                                    state.aot_cache_hits.fetch_add(1, Ordering::Relaxed);
                                    append_log(
                                        &state,
                                        &job_id,
                                        &format!(
                                            "[cache] reusing verified {} artifact {} for {} / {}",
                                            target.format.as_str(),
                                            &cached.sha256[..12.min(cached.sha256.len())],
                                            target.normalized_target,
                                            profile.id
                                        ),
                                    )
                                    .await;
                                    let output = CompiledOutputRecord {
                                        requested_target: target.requested_target.clone(),
                                        normalized_target: target.normalized_target.clone(),
                                        format: target.format,
                                        artifact_backend: Some(target.artifact_backend),
                                        aot_compatibility_profile_id: Some(profile.id.clone()),
                                        operating_system: target.operating_system.clone(),
                                        architecture: target.architecture.clone(),
                                        pointer_width: target.pointer_width,
                                        cpu_feature_profile: target.cpu_feature_profile.clone(),
                                        sha256: cached.sha256,
                                        size_bytes: cached.size_bytes.max(0) as u64,
                                        content_relative_path: cached.relative_path,
                                    };
                                    return UnitResult::Ok {
                                        index,
                                        output,
                                        bytes: None,
                                    };
                                }
                            }
                        }
                    }
                }
            }
            let extension = artifact_extension(target.format);
            let output_path = work_dir.join(format!("unit-{index:04}.{extension}"));
            append_log(
                &state,
                &job_id,
                &format!(
                    "[compile] {} / {:?} / {}",
                    target.normalized_target, profile.artifact_backend, profile.id
                ),
            )
            .await;
            match compile_cancellable(
                &executable,
                &input_path,
                &output_path,
                &target.normalized_target,
                &options,
                &cancel,
                &cancel_notify,
                timeout_secs,
            )
            .await
            {
                Ok(true) => {}
                Ok(false) => return UnitResult::Cancelled,
                Err(error) => return UnitResult::Err(format!("{error:#}")),
            }
            match tokio::fs::read(&output_path).await {
                Ok(bytes) => {
                    let sha256 = storage::sha256_bytes(&bytes);
                    let size_bytes = bytes.len() as u64;
                    let relative_path = artifact_relative_path(&sha256, target.format);
                    let output = CompiledOutputRecord {
                        requested_target: target.requested_target.clone(),
                        normalized_target: target.normalized_target.clone(),
                        format: target.format,
                        artifact_backend: Some(target.artifact_backend),
                        aot_compatibility_profile_id: Some(profile.id.clone()),
                        operating_system: target.operating_system.clone(),
                        architecture: target.architecture.clone(),
                        pointer_width: target.pointer_width,
                        cpu_feature_profile: target.cpu_feature_profile.clone(),
                        sha256,
                        size_bytes,
                        content_relative_path: relative_path,
                    };
                    let _ = tokio::fs::remove_file(&output_path).await;
                    UnitResult::Ok {
                        index,
                        output,
                        bytes: Some(bytes),
                    }
                }
                Err(error) => UnitResult::Err(format!("reading compiled output failed: {error}")),
            }
        }
    });
    let results = stream::iter(futures).buffer_unordered(max_parallel).collect::<Vec<_>>().await;
    let mut compiled_outputs: Vec<(usize, CompiledOutputRecord)> = Vec::new();
    for result in results {
        match result {
            UnitResult::Ok {
                index,
                output,
                bytes,
            } => {
                if let Some(bytes) = bytes {
                    store_artifact_bytes(state, job_id, &input_sha256, &output, &bytes).await?;
                }
                compiled_outputs.push((index, output));
            }
            UnitResult::Cancelled => bail!("cancelled"),
            UnitResult::Err(message) => bail!("{message}"),
        }
    }
    compiled_outputs.sort_by_key(|(index, _)| *index);
    let mut outputs: Vec<CompiledOutputRecord> = compiled_outputs.into_iter().map(|(_, output)| output).collect();
    if cancel.load(Ordering::SeqCst) {
        bail!("cancelled");
    }

    let publish_raw = request
        .publish_raw_wasm
        .unwrap_or(execution_model == "CORE_WASM");
    if publish_raw && execution_model == "CORE_WASM" {
        let raw_sha = input_sha256.clone();
        let relative_path = artifact_relative_path(&raw_sha, ArtifactFormat::RawWasm);
        let raw_record = CompiledOutputRecord {
            requested_target: "wasm32".into(),
            normalized_target: "wasm32".into(),
            format: ArtifactFormat::RawWasm,
            artifact_backend: None,
            aot_compatibility_profile_id: None,
            operating_system: None,
            architecture: "wasm32".into(),
            pointer_width: 32,
            cpu_feature_profile: None,
            sha256: raw_sha,
            size_bytes: input_size,
            content_relative_path: relative_path,
        };
        store_artifact_bytes(state, job_id, &input_sha256, &raw_record, &input_bytes).await?;
        outputs.push(raw_record);
    }

    let artifact_targets = aggregate_targets(&outputs);
    let record = BuildRecord {
        schema_version: 1,
        input_file: input_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("input.wasm")
            .to_string(),
        input_sha256,
        runtime_contract: RuntimeContractRecord {
            execution_model,
            invocation_protocol,
            export_name: request.export_name.clone(),
            contract_metadata: request.contract_metadata.clone(),
        },
        resolved_profiles: resolved.profiles.clone(),
        requested_targets: targets.iter().map(|target| target.requested_target.clone()).collect(),
        compiled_outputs: outputs,
        compiler_provenance: provenance,
        compile_options: options,
        artifact_targets,
        aot_compatibility_selector: "generations".into(),
        selected_aot_generations: resolved.generations,
    };
    Ok(record)
}

async fn store_artifact_bytes(
    state: &AppState,
    job_id: &str,
    input_sha256: &str,
    output: &CompiledOutputRecord,
    bytes: &[u8],
) -> Result<()> {
    let destination = storage::artifact_content_path(&state.config, &output.sha256, output.format)?;
    storage::write_content(&destination, bytes, false)?;
    db::artifacts::store(&state.pool, job_id, input_sha256, output).await?;
    Ok(())
}
