use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, bail, Context, Result};
use futures_util::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::Row;
use wasmline_ui_core::aot::{
    artifact_extension, create_targets, resolve_profiles, AotCompatibilityProfileSpec, TargetSpec,
};
use wasmline_ui_core::EngineKind;
use wasmline_ui_core::compiler::{compile as compile_with_wasmtime, AotCompileOptions};
use wasmline_ui_proto::{
    AotCompatibilityProfile, ArtifactFormat, ArtifactTarget, ArtifactVariant, RuntimeContract,
};

use crate::compiler_cache::ensure_compiler;
use crate::db::now_rfc3339;
use crate::state::{AppState, LogEvent};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BuildRequest {
    pub execution_model: Option<String>,
    pub invocation_protocol: Option<String>,
    pub export_name: Option<String>,
    pub contract_metadata: HashMap<String, String>,
    pub generations: Vec<String>,
    pub targets: Vec<String>,
    pub backends: Vec<String>,
    pub auto_download: Option<bool>,
    pub publish_raw_wasm: Option<bool>,
    pub max_parallel: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeContractRecord {
    pub execution_model: String,
    pub invocation_protocol: String,
    pub export_name: Option<String>,
    #[serde(default)]
    pub contract_metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompiledOutputRecord {
    pub requested_target: String,
    pub normalized_target: String,
    pub format: ArtifactFormat,
    pub artifact_backend: Option<EngineKind>,
    pub aot_compatibility_profile_id: Option<String>,
    pub operating_system: Option<String>,
    pub architecture: String,
    pub pointer_width: u32,
    pub cpu_feature_profile: Option<String>,
    pub sha256: String,
    pub size_bytes: u64,
    pub content_relative_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompilerProvenanceRecord {
    pub profile_id: String,
    pub artifact_backend: EngineKind,
    pub wasmtime_version: String,
    pub wasmtime_distribution_version: String,
    pub build_host: String,
    pub compiler_archive_sha256: String,
    pub compiler_executable_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactVariantRecord {
    pub aot_compatibility_profile_ids: Vec<String>,
    pub sha256: String,
    pub size_bytes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactTargetRecord {
    pub format: ArtifactFormat,
    pub operating_system: Option<String>,
    pub architecture: Option<String>,
    pub pointer_width: Option<i32>,
    pub cpu_feature_profile: Option<String>,
    pub variants: Vec<ArtifactVariantRecord>,
}

impl ArtifactTargetRecord {
    pub fn to_proto(&self) -> ArtifactTarget {
        ArtifactTarget {
            format: self.format as i32,
            operating_system: self.operating_system.clone(),
            architecture: self.architecture.clone(),
            pointer_width: self.pointer_width,
            cpu_feature_profile: self.cpu_feature_profile.clone(),
            variants: self
                .variants
                .iter()
                .map(|variant| ArtifactVariant {
                    aot_compatibility_profile_ids: variant.aot_compatibility_profile_ids.clone(),
                    sha256: variant.sha256.clone(),
                    size_bytes: variant.size_bytes,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildRecord {
    pub schema_version: u32,
    pub input_file: String,
    pub input_sha256: String,
    pub runtime_contract: RuntimeContractRecord,
    pub resolved_profiles: Vec<AotCompatibilityProfileSpec>,
    pub requested_targets: Vec<String>,
    pub compiled_outputs: Vec<CompiledOutputRecord>,
    pub compiler_provenance: Vec<CompilerProvenanceRecord>,
    pub compile_options: AotCompileOptions,
    pub artifact_targets: Vec<ArtifactTargetRecord>,
    pub aot_compatibility_selector: String,
    pub selected_aot_generations: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobView {
    pub id: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub input_name: String,
    pub input_sha256: String,
    pub input_size: i64,
    pub request: serde_json::Value,
    pub error: Option<String>,
    pub logs: Option<String>,
    pub record: Option<serde_json::Value>,
}

fn job_from_row(row: &sqlx::sqlite::SqliteRow) -> JobView {
    let request_json: String = row.get("request_json");
    let record_json: Option<String> = row.get("record_json");
    JobView {
        id: row.get("id"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        input_name: row.get("input_name"),
        input_sha256: row.get("input_sha256"),
        input_size: row.get("input_size"),
        request: serde_json::from_str(&request_json).unwrap_or(serde_json::Value::Null),
        error: row.get("error"),
        logs: row.get("logs"),
        record: record_json.and_then(|value| serde_json::from_str(&value).ok()),
    }
}

pub async fn fetch_jobs(state: &AppState, limit: i64) -> Result<Vec<JobView>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, NULL AS logs FROM jobs ORDER BY created_at DESC LIMIT ?1",
    )
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows.iter().map(job_from_row).collect())
}

pub async fn fetch_job(state: &AppState, id: &str) -> Result<Option<JobView>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, error, record_json, logs FROM jobs WHERE id = ?1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(row.as_ref().map(job_from_row))
}

pub async fn append_log(state: &AppState, job_id: &str, line: &str) {
    let trimmed = line.trim_end();
    let now = now_rfc3339();
    let _ = sqlx::query("UPDATE jobs SET logs = logs || ?1, updated_at = ?2 WHERE id = ?3")
        .bind(format!("{trimmed}\n"))
        .bind(&now)
        .bind(job_id)
        .execute(&state.pool)
        .await;
    let _ = state.logs_tx.send(LogEvent {
        job_id: job_id.to_string(),
        line: trimmed.to_string(),
        timestamp: now,
    });
}

async fn set_status(state: &AppState, job_id: &str, status: &str, error: Option<&str>) {
    let now = now_rfc3339();
    let _ = sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2, error = COALESCE(?3, error) WHERE id = ?4")
        .bind(status)
        .bind(&now)
        .bind(error)
        .bind(job_id)
        .execute(&state.pool)
        .await;
}

async fn finish_job(state: &AppState, job_id: &str, status: &str, record: Option<&BuildRecord>, error: Option<&str>) {
    let now = now_rfc3339();
    let record_json = record.and_then(|record| serde_json::to_string(record).ok());
    let _ = sqlx::query("UPDATE jobs SET status = ?1, updated_at = ?2, record_json = COALESCE(?3, record_json), error = ?4 WHERE id = ?5")
        .bind(status)
        .bind(&now)
        .bind(record_json)
        .bind(error)
        .bind(job_id)
        .execute(&state.pool)
        .await;
}

pub async fn create_job(
    state: &AppState,
    input_name: String,
    input_bytes: &[u8],
    request: &BuildRequest,
) -> Result<JobView> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_rfc3339();
    let input_dir = state.config.jobs_dir.join(&id);
    std::fs::create_dir_all(&input_dir)?;
    let input_path = input_dir.join("input.wasm");
    std::fs::write(&input_path, input_bytes)?;
    let input_sha256 = hex::encode(Sha256::digest(input_bytes));
    let request_json = serde_json::to_string(request)?;
    sqlx::query(
        "INSERT INTO jobs (id, status, created_at, updated_at, input_name, input_sha256, input_size, request_json, logs) VALUES (?1, 'queued', ?2, ?2, ?3, ?4, ?5, ?6, '')",
    )
    .bind(&id)
    .bind(&now)
    .bind(&input_name)
    .bind(&input_sha256)
    .bind(input_bytes.len() as i64)
    .bind(&request_json)
    .execute(&state.pool)
    .await?;
    state
        .cancels
        .lock()
        .await
        .insert(id.clone(), Arc::new(AtomicBool::new(false)));
    let view = fetch_job(state, &id).await?.ok_or_else(|| anyhow!("job was not stored"))?;
    Ok(view)
}

pub async fn retry_job(state: &AppState, old_id: &str) -> Result<JobView> {
    let old = fetch_job(state, old_id)
        .await?
        .ok_or_else(|| anyhow!("job not found"))?;
    let old_dir = state.config.jobs_dir.join(old_id);
    let input_path = old_dir.join("input.wasm");
    let bytes = std::fs::read(&input_path).with_context(|| format!("input file missing for job {old_id}"))?;
    let request: BuildRequest = serde_json::from_value(old.request.clone()).unwrap_or_default();
    let view = create_job(state, old.input_name, &bytes, &request).await?;
    let new_id = view.id.clone();
    let new_path = state.config.jobs_dir.join(&new_id).join("input.wasm");
    spawn_build_job(state.clone(), new_id, new_path, request);
    Ok(view)
}

pub fn spawn_build_job(state: AppState, job_id: String, input_path: PathBuf, request: BuildRequest) {
    tokio::spawn(async move {
        run_job(state, job_id, input_path, request).await;
    });
}

pub async fn cancel_job(state: &AppState, job_id: &str) -> Result<()> {
    let cancel = state.cancels.lock().await.get(job_id).cloned();
    if let Some(cancel) = cancel {
        cancel.store(true, Ordering::SeqCst);
        append_log(state, job_id, "[cancel] cancellation requested").await;
    }
    Ok(())
}

async fn run_job(state: AppState, job_id: String, input_path: PathBuf, request: BuildRequest) {
    let permit = match state.build_slots.clone().acquire_owned().await {
        Ok(permit) => permit,
        Err(_) => return,
    };
    let cancel = state
        .cancels
        .lock()
        .await
        .entry(job_id.clone())
        .or_insert_with(|| Arc::new(AtomicBool::new(false)))
        .clone();
    if cancel.load(Ordering::SeqCst) {
        finish_job(&state, &job_id, "cancelled", None, None).await;
        drop(permit);
        return;
    }
    set_status(&state, &job_id, "running", None).await;
    append_log(&state, &job_id, "[start] preparing build").await;
    match execute_build(&state, &job_id, &input_path, &request, &cancel).await {
        Ok(record) => {
            append_log(&state, &job_id, "[done] build completed").await;
            finish_job(&state, &job_id, "succeeded", Some(&record), None).await;
        }
        Err(error) => {
            if cancel.load(Ordering::SeqCst) {
                append_log(&state, &job_id, "[cancel] build cancelled").await;
                finish_job(&state, &job_id, "cancelled", None, None).await;
            } else {
                let message = format!("{error:#}");
                append_log(&state, &job_id, &format!("[error] {message}")).await;
                finish_job(&state, &job_id, "failed", None, Some(&message)).await;
            }
        }
    }
    drop(permit);
}

fn parse_engine_kind(value: &str) -> Option<EngineKind> {
    match value.trim().to_ascii_uppercase().as_str() {
        "CRANELIFT" => Some(EngineKind::Cranelift),
        "PULLEY" => Some(EngineKind::Pulley),
        _ => None,
    }
}

async fn execute_build(
    state: &AppState,
    job_id: &str,
    input_path: &Path,
    request: &BuildRequest,
    cancel: &Arc<AtomicBool>,
) -> Result<BuildRecord> {
    let input_bytes = std::fs::read(input_path)?;
    if input_bytes.len() < 8 || &input_bytes[..4] != b"\0asm" {
        bail!("input is not a WebAssembly binary (missing \\0asm magic)");
    }
    let input_sha256 = hex::encode(Sha256::digest(&input_bytes));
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

    enum UnitResult {
        Ok { index: usize, output: CompiledOutputRecord, bytes: Vec<u8> },
        Cancelled,
        Err(String),
    }

    let units_owned = units.clone();
    let futures = units_owned.into_iter().enumerate().map(|(index, (target, profile))| {
        let state = state.clone();
        let job_id = job_id.to_string();
        let input_path = input_path.to_path_buf();
        let work_dir = job_work_dir.clone();
        let options = options.clone();
        let executable = compilers.get(&profile.id).unwrap().0.clone();
        let cancel = cancel.clone();
        async move {
            if cancel.load(Ordering::SeqCst) {
                return UnitResult::Cancelled;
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
            let normalized = target.normalized_target.clone();
            let input_for_task = input_path.clone();
            let output_for_task = output_path.clone();
            let compile_result = tokio::task::spawn_blocking(move || {
                compile_with_wasmtime(
                    &executable,
                    &input_for_task,
                    &output_for_task,
                    &normalized,
                    &options,
                )
            })
            .await;
            match compile_result {
                Ok(Ok(())) => {}
                Ok(Err(error)) => return UnitResult::Err(format!("{error}#")),
                Err(error) => return UnitResult::Err(format!("compile task failed: {error}")),
            }
            match std::fs::read(&output_path) {
                Ok(bytes) => {
                    let sha256 = hex::encode(Sha256::digest(&bytes));
                    let size_bytes = bytes.len() as u64;
                    let relative_path = format!("artifacts/sha256/{}/{}.{}", &sha256[..2], sha256, extension);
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
                    let _ = std::fs::remove_file(&output_path);
                    UnitResult::Ok {
                        index,
                        output,
                        bytes,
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
                store_artifact_bytes(state, job_id, &input_sha256, &output, &bytes).await?;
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
        let relative_path = format!("artifacts/sha256/{}/{}.wasm", &raw_sha[..2], raw_sha);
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
    let prefix = &output.sha256[..2];
    let extension = artifact_extension(output.format);
    let destination = state
        .config
        .artifacts_dir
        .join("sha256")
        .join(prefix)
        .join(format!("{}.{}", output.sha256, extension));
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if !destination.exists() {
        let temp = destination.with_extension(format!("{}.tmp", uuid::Uuid::new_v4().simple()));
        std::fs::write(&temp, bytes)?;
        std::fs::rename(&temp, &destination)?;
    }
    let now = now_rfc3339();
    sqlx::query(
        "INSERT INTO artifacts (sha256, size_bytes, format, backend, profile_id, requested_target, normalized_target, source_job, source_input_sha256, relative_path, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(sha256) DO UPDATE SET
           size_bytes = excluded.size_bytes,
           format = excluded.format,
           backend = excluded.backend,
           profile_id = COALESCE(excluded.profile_id, artifacts.profile_id),
           requested_target = COALESCE(excluded.requested_target, artifacts.requested_target),
           normalized_target = COALESCE(excluded.normalized_target, artifacts.normalized_target),
           source_input_sha256 = COALESCE(excluded.source_input_sha256, artifacts.source_input_sha256),
           relative_path = excluded.relative_path",
    )
    .bind(&output.sha256)
    .bind(output.size_bytes as i64)
    .bind(output.format.as_str())
    .bind(output.artifact_backend.map(|backend| backend.as_str()))
    .bind(&output.aot_compatibility_profile_id)
    .bind(&output.requested_target)
    .bind(&output.normalized_target)
    .bind(job_id)
    .bind(input_sha256)
    .bind(&output.content_relative_path)
    .bind(&now)
    .execute(&state.pool)
    .await?;
    Ok(())
}

fn aggregate_targets(outputs: &[CompiledOutputRecord]) -> Vec<ArtifactTargetRecord> {
    #[derive(Clone)]
    struct Group {
        format: ArtifactFormat,
        operating_system: Option<String>,
        architecture: Option<String>,
        pointer_width: Option<i32>,
        cpu_feature_profile: Option<String>,
        variants: BTreeMap<(String, i64), BTreeSet<String>>,
    }
    let mut groups: BTreeMap<(String, String, String, String, String), Group> = BTreeMap::new();
    for output in outputs {
        let key = (
            output.format.as_str().to_string(),
            output.operating_system.clone().unwrap_or_default(),
            output.architecture.clone(),
            output.pointer_width.to_string(),
            output.cpu_feature_profile.clone().unwrap_or_default(),
        );
        let group = groups.entry(key).or_insert_with(|| Group {
            format: output.format,
            operating_system: output.operating_system.clone(),
            architecture: Some(output.architecture.clone()),
            pointer_width: Some(output.pointer_width as i32),
            cpu_feature_profile: output.cpu_feature_profile.clone(),
            variants: BTreeMap::new(),
        });
        let entry = group
            .variants
            .entry((output.sha256.clone(), output.size_bytes as i64))
            .or_default();
        if let Some(profile_id) = &output.aot_compatibility_profile_id {
            entry.insert(profile_id.clone());
        }
    }
    groups
        .into_values()
        .map(|group| {
            let mut variants = group
                .variants
                .into_iter()
                .map(|((sha256, size_bytes), profile_ids)| ArtifactVariantRecord {
                    aot_compatibility_profile_ids: profile_ids.into_iter().collect(),
                    sha256,
                    size_bytes,
                })
                .collect::<Vec<_>>();
            variants.sort_by(|a, b| {
                (a.aot_compatibility_profile_ids.join("\0"), a.sha256.as_str())
                    .cmp(&(b.aot_compatibility_profile_ids.join("\0"), b.sha256.as_str()))
            });
            ArtifactTargetRecord {
                format: group.format,
                operating_system: group.operating_system,
                architecture: group.architecture,
                pointer_width: group.pointer_width,
                cpu_feature_profile: group.cpu_feature_profile,
                variants,
            }
        })
        .collect()
}

/// Builds the protobuf RuntimeContract for signing from a stored build record.
pub fn runtime_contract_to_proto(record: &RuntimeContractRecord) -> Result<RuntimeContract> {
    let execution_model = match record.execution_model.as_str() {
        "CORE_WASM" => wasmline_ui_proto::ExecutionModel::CoreWasm as i32,
        "COMPONENT_MODEL" => wasmline_ui_proto::ExecutionModel::ComponentModel as i32,
        other => bail!("unsupported execution model '{other}'"),
    };
    let invocation_protocol = match record.invocation_protocol.as_str() {
        "WASMLINE_SERVICE" => wasmline_ui_proto::InvocationProtocol::WasmlineService as i32,
        "COMPONENT_EXPORT" => wasmline_ui_proto::InvocationProtocol::ComponentExport as i32,
        "RAW_EXPORT" => wasmline_ui_proto::InvocationProtocol::RawExport as i32,
        other => bail!("unsupported invocation protocol '{other}'"),
    };
    Ok(RuntimeContract {
        execution_model,
        invocation_protocol,
        export_name: record.export_name.clone(),
        contract_metadata: record.contract_metadata.clone(),
        raw_abi: None,
    })
}

pub fn profile_to_proto(profile: &AotCompatibilityProfileSpec) -> AotCompatibilityProfile {
    AotCompatibilityProfile {
        id: profile.id.clone(),
        artifact_backend: profile.artifact_backend as i32,
        wasmtime_version: profile.wasmtime_version.clone(),
        wasmtime_distribution_version: profile.wasmtime_distribution_version.clone(),
        compile_profile_schema_version: profile.compile_profile_schema_version as i32,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignManifestRequest {
    pub build_id: String,
    pub plugin_id: String,
    pub version: String,
    #[serde(default)]
    pub version_code: Option<i64>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub home_page_url: Option<String>,
    #[serde(default)]
    pub build_timestamp: Option<i64>,
    #[serde(default)]
    pub public_key_id: Option<String>,
    #[serde(default)]
    pub metadata: Option<HashMap<String, String>>,
}
