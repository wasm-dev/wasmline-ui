//! Headless CLI subcommands for local & CI scripting without launching the HTTP server.

use anyhow::{bail, Context, Result};
use serde_json::json;
use wasmline_ui_core::aot::{bundled_lock, compiler_asset_for, profile_matrix};
use wasmline_ui_core::compiler::{verify_compiler, AotCompileOptions};
use wasmline_ui_core::diff::diff_wasm_analyses;
use wasmline_ui_core::manifest::{
    decode_envelope, decode_signed_manifest, inspect_signature, keypair_from_seed,
    validate_envelope,
};
use wasmline_ui_core::wasm::{analyze_wasm, build_size_analysis, preflight_check};

use crate::api::keys::generate_random_seed;
use crate::compiler_cache::{executable_path, install_compiler, is_installed, remove_compiler};
use crate::config::{
    AnalyzeArgs, CommonArgs, CompilersAction, CompilersArgs, Config, DiffArgs, GcArgs, InspectArgs,
    KeygenArgs, ServeArgs,
};
use crate::state::AppState;
use crate::storage::{directory_size, sha256_bytes, sha256_file};

pub fn run_analyze(args: AnalyzeArgs) -> Result<()> {
    let bytes = std::fs::read(&args.input)
        .with_context(|| format!("reading {}", args.input.display()))?;
    let wasm = analyze_wasm(&bytes)?;
    let size = build_size_analysis(&wasm);
    let diagnostics = if args.check_compat {
        preflight_check(&wasm, &AotCompileOptions::default())
    } else {
        Vec::new()
    };

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "wasm": wasm,
                "size": size,
                "diagnostics": diagnostics,
            }))?
        );
    } else {
        println!("File:       {}", args.input.display());
        println!("SHA-256:    {}", wasm.sha256);
        println!("Kind:       {} ({}, v{})", wasm.kind, wasm.encoding, wasm.version);
        println!(
            "Size:       {} bytes (code {} bytes, data {} bytes)",
            wasm.file_size, wasm.code_bytes, wasm.data_bytes
        );
        println!(
            "Counts:     {} functions, {} imports, {} exports, {} sections",
            wasm.functions.len(),
            wasm.imports.len(),
            wasm.exports.len(),
            wasm.sections.len()
        );
        if !wasm.features.is_empty() {
            println!("Features:   {}", wasm.features.join(", "));
        }
        if args.check_compat {
            println!("\nPre-flight AOT compatibility:");
            for d in &diagnostics {
                println!("  [{}] {}: {}", d.level.to_uppercase(), d.code, d.message);
            }
        }
    }

    if args.check_compat && diagnostics.iter().any(|d| d.level == "error") {
        bail!("Wasm binary failed AOT compatibility pre-flight checks");
    }
    Ok(())
}

pub fn run_inspect(args: InspectArgs) -> Result<()> {
    let bytes = std::fs::read(&args.input)
        .with_context(|| format!("reading {}", args.input.display()))?;
    let sha256 = sha256_bytes(&bytes);
    let envelope = decode_envelope(&bytes)?;
    let envelope_err = validate_envelope(&envelope).err().map(|e| e.to_string());
    let sig = inspect_signature(&envelope, &args.trusted_keys);
    let (_, manifest) = decode_signed_manifest(&bytes)?;
    let lock = bundled_lock()?;
    let known: std::collections::BTreeSet<&str> =
        lock.profiles.iter().map(|p| p.id.as_str()).collect();
    let unknown: Vec<&str> = manifest
        .aot_compatibility_profiles
        .iter()
        .map(|p| p.id.as_str())
        .filter(|id| !known.contains(id))
        .collect();

    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "sha256": sha256,
                "sizeBytes": bytes.len(),
                "valid": envelope_err.is_none(),
                "validationError": envelope_err,
                "signature": sig,
                "manifest": manifest,
                "unknownProfileIds": unknown,
            }))?
        );
    } else {
        println!("Manifest:   {}", args.input.display());
        println!("SHA-256:    {sha256}");
        println!("Plugin:     {} @ {} (code {})", manifest.plugin_id, manifest.version, manifest.version_code);
        println!("Signature:  {} ({}, v{})", sig.status, sig.algorithm, sig.format_version);
        println!(
            "Profiles:   {} total ({} unknown)",
            manifest.aot_compatibility_profiles.len(),
            unknown.len()
        );
        println!("Targets:    {}", manifest.artifact_targets.len());
    }
    Ok(())
}

pub fn run_diff(args: DiffArgs) -> Result<()> {
    let left_bytes = std::fs::read(&args.left)
        .with_context(|| format!("reading {}", args.left.display()))?;
    let right_bytes = std::fs::read(&args.right)
        .with_context(|| format!("reading {}", args.right.display()))?;
    let left = analyze_wasm(&left_bytes)?;
    let right = analyze_wasm(&right_bytes)?;
    let report = diff_wasm_analyses(&left, &right);

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "Total size: {} -> {} ({:+} bytes)",
            report.file_size.left, report.file_size.right, report.file_size.delta
        );
        println!(
            "Code size:  {} -> {} ({:+} bytes)",
            report.code_bytes.left, report.code_bytes.right, report.code_bytes.delta
        );
        println!(
            "Data size:  {} -> {} ({:+} bytes)",
            report.data_bytes.left, report.data_bytes.right, report.data_bytes.delta
        );
        println!(
            "Functions:  +{} added, -{} removed, ~{} changed",
            report.added_function_count,
            report.removed_function_count,
            report.changed_function_count
        );
        for f in report.functions.iter().take(10) {
            println!("  [{:<7}] {:+8} B  {}", f.status, f.delta_bytes, f.name);
        }
    }
    Ok(())
}

pub fn run_keygen(args: KeygenArgs) -> Result<()> {
    let seed = generate_random_seed();
    let (seed_hex, public_key_hex) = keypair_from_seed(seed);
    let key_id = format!("key-{}", &public_key_hex[..8]);
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "algorithm": "Ed25519",
                "keyId": key_id,
                "publicKeyHex": public_key_hex,
                "seedHex": seed_hex,
                "envHint": format!("WASMLINE_UI_SIGNING_KEY={seed_hex}"),
            }))?
        );
    } else {
        println!("Algorithm:    Ed25519");
        println!("Key ID:       {key_id}");
        println!("Public Key:   {public_key_hex}");
        println!("Private Seed: {seed_hex}");
        println!("\nExport for signing:");
        println!("  export WASMLINE_UI_SIGNING_KEY={seed_hex}");
        println!("  export WASMLINE_UI_TRUSTED_KEYS={public_key_hex}");
    }
    Ok(())
}

pub async fn run_compilers(args: CompilersArgs) -> Result<()> {
    let config = Config::from_serve(ServeArgs {
        host: None,
        port: None,
        open: false,
        common: CommonArgs {
            wasmline_home: args.wasmline_home,
            cache_dir: args.cache_dir,
            build_host: args.build_host,
            ..CommonArgs::default()
        },
    });
    let lock = bundled_lock()?;
    let host = config.build_host.clone();

    match args.action {
        CompilersAction::List => {
            let mut rows = Vec::new();
            for entry in profile_matrix(&lock) {
                for asset in entry.compiler_assets {
                    if asset.build_host != host {
                        continue;
                    }
                    rows.push(json!({
                        "profileId": entry.profile.id,
                        "backend": entry.profile.artifact_backend.as_str(),
                        "wasmtimeVersion": entry.profile.wasmtime_version,
                        "buildHost": asset.build_host,
                        "archiveName": asset.archive_name,
                        "installed": is_installed(&config, &asset),
                    }));
                }
            }
            if args.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "buildHost": host, "assets": rows }))?);
            } else {
                println!("Build host: {host}");
                for r in &rows {
                    let status = if r["installed"].as_bool().unwrap_or(false) { "installed" } else { "missing" };
                    println!(
                        "  [{:<9}] {} · {} · {}",
                        status,
                        r["backend"].as_str().unwrap_or(""),
                        r["wasmtimeVersion"].as_str().unwrap_or(""),
                        r["profileId"].as_str().unwrap_or("")
                    );
                }
            }
        }
        CompilersAction::Install { profile_id } => {
            let state = AppState::new(config.clone()).await?;
            if profile_id == "all" {
                let mut seen = std::collections::BTreeSet::new();
                for binding in &lock.profile_compiler_bindings {
                    if binding.build_host != host {
                        continue;
                    }
                    if !seen.insert(binding.compiler_archive_sha256.clone()) {
                        continue;
                    }
                    if let Some(asset) = compiler_asset_for(&lock, &binding.profile_id, &host) {
                        let path = install_compiler(&state, &asset).await?;
                        println!("Installed {} -> {}", asset.archive_name, path.display());
                    }
                }
            } else {
                let asset = compiler_asset_for(&lock, &profile_id, &host)
                    .ok_or_else(|| anyhow::anyhow!("no compiler asset for profile '{profile_id}' on host '{host}'"))?;
                let path = install_compiler(&state, &asset).await?;
                if args.json {
                    println!("{}", serde_json::to_string_pretty(&json!({ "ok": true, "executable": path }))?);
                } else {
                    println!("Installed {} -> {}", asset.archive_name, path.display());
                }
            }
        }
        CompilersAction::Verify => {
            let mut checked = 0usize;
            let mut failures = Vec::new();
            for asset in &lock.compiler_assets {
                if !is_installed(&config, asset) {
                    continue;
                }
                checked += 1;
                let exe = executable_path(&config, asset);
                let digest = sha256_file(&exe)?;
                if !digest.eq_ignore_ascii_case(&asset.executable_sha256) {
                    failures.push(format!("{}: executable SHA-256 mismatch", asset.archive_name));
                    continue;
                }
                if asset.build_host == host {
                    let expected_ver = lock
                        .profiles
                        .iter()
                        .find(|p| {
                            lock.profile_compiler_bindings.iter().any(|b| {
                                b.profile_id == p.id
                                    && b.compiler_archive_sha256 == asset.archive_sha256
                                    && b.build_host == asset.build_host
                            })
                        })
                        .map(|p| p.wasmtime_version.as_str())
                        .unwrap_or("");
                    if !expected_ver.is_empty() {
                        if let Err(err) = verify_compiler(&exe, expected_ver) {
                            failures.push(format!("{}: {err}", asset.archive_name));
                        }
                    }
                }
            }
            if args.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "checked": checked, "ok": failures.is_empty(), "failures": failures }))?);
            } else {
                println!("Verified {checked} installed compiler asset(s); {} failure(s).", failures.len());
                for f in &failures {
                    println!("  FAIL: {f}");
                }
            }
            if !failures.is_empty() {
                bail!("compiler verification failed");
            }
        }
        CompilersAction::Clean => {
            let mut removed = 0usize;
            for asset in &lock.compiler_assets {
                if is_installed(&config, asset) {
                    remove_compiler(&config, asset)?;
                    removed += 1;
                }
            }
            if args.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "ok": true, "removed": removed }))?);
            } else {
                println!("Removed {removed} cached compiler asset(s).");
            }
        }
    }
    Ok(())
}

pub async fn run_gc(args: GcArgs) -> Result<()> {
    let config = Config::from_serve(ServeArgs {
        host: None,
        port: None,
        open: false,
        common: CommonArgs {
            wasmline_home: args.wasmline_home,
            data_dir: args.data_dir,
            ..CommonArgs::default()
        },
    });
    let pool = crate::db::connect(&config.db_path).await?;
    let all = args.all || (!args.temp && !args.inputs && !args.analyses && !args.orphans);
    let mut freed_bytes = 0u64;
    let mut cleared = Vec::new();

    if all || args.analyses {
        let (_, bytes) = crate::db::analyses::stats(&pool).await?;
        let n = crate::db::analyses::clear_all(&pool).await?;
        if n > 0 {
            freed_bytes += bytes.max(0) as u64;
        }
        cleared.push("analysisCache");
    }
    if all || args.inputs {
        if let Ok(entries) = std::fs::read_dir(&config.jobs_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let s = directory_size(&p);
                    if std::fs::remove_dir_all(&p).is_ok() {
                        freed_bytes += s;
                    }
                }
            }
        }
        cleared.push("jobInputs");
    }
    if all || args.orphans {
        let orphans = crate::db::artifacts::list_orphans(&pool).await?;
        for orphan in orphans {
            if let Ok(path) = crate::storage::artifact_path(
                &config,
                &orphan.relative_path,
                &orphan.sha256,
                &orphan.format,
            ) {
                let _ = std::fs::remove_file(&path);
            }
            crate::db::artifacts::delete(&pool, &orphan.sha256).await?;
            freed_bytes += orphan.size_bytes.max(0) as u64;
        }
        cleared.push("orphanArtifacts");
    }
    if all || args.temp {
        for dir in [&config.cache_dir, &config.artifacts_dir, &config.packages_dir, &config.jobs_dir] {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.ends_with(".tmp") || name.starts_with(".download-") || name.starts_with(".install-") {
                        let p = entry.path();
                        if p.is_dir() {
                            let s = directory_size(&p);
                            if std::fs::remove_dir_all(&p).is_ok() {
                                freed_bytes += s;
                            }
                        } else if let Ok(m) = entry.metadata() {
                            if std::fs::remove_file(&p).is_ok() {
                                freed_bytes += m.len();
                            }
                        }
                    }
                }
            }
        }
        cleared.push("tempFiles");
    }
    if all {
        let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)").execute(&pool).await;
        let _ = sqlx::query("VACUUM").execute(&pool).await;
        cleared.push("vacuumDb");
    }

    if args.json {
        println!("{}", serde_json::to_string_pretty(&json!({ "ok": true, "cleared": cleared, "freedBytes": freed_bytes }))?);
    } else {
        println!("GC completed ({}): freed {} bytes.", cleared.join(", "), freed_bytes);
    }
    Ok(())
}
