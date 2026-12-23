use std::collections::BTreeSet;
use std::io::{Cursor, Write};

use axum::extract::{Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use super::download::download;
use super::error::{ApiError, ApiResult};
use crate::build::SignManifestRequest;
use crate::state::AppState;
use crate::{db, github, storage, wlm};

pub async fn wlm_inspect(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> ApiResult<Json<Value>> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut url_text: Option<String> = None;
    let mut extra_keys: Vec<String> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let bytes = field
                .bytes()
                .await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            file_bytes = Some(bytes.to_vec());
        } else if name == "url" {
            url_text = Some(field.text().await.unwrap_or_default());
        } else if name == "trustedPublicKeys" || name == "trustedKey" {
            let raw = field.text().await.unwrap_or_default();
            if let Ok(list) = serde_json::from_str::<Vec<String>>(&raw) {
                extra_keys.extend(list);
            } else {
                for part in raw.split([',', '\n', ' ']) {
                    let trimmed = part.trim();
                    if !trimmed.is_empty() {
                        extra_keys.push(trimmed.to_string());
                    }
                }
            }
        }
    }

    if let Some(bytes) = file_bytes {
        let trusted = wlm::collect_trusted_keys(&state, &extra_keys).await;
        return Ok(Json(wlm::inspect_wlm_bytes_with_trusted(
            &state, &bytes, &trusted,
        )));
    }
    if let Some(url) = url_text.filter(|value| !value.trim().is_empty()) {
        let resolved = github::resolve_github(&state, &url)
            .await
            .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
        return Ok(Json(json!({ "source": "github", "github": resolved })));
    }
    Err(ApiError::bad_request(
        "provide a manifest.wlm file or a GitHub URL",
    ))
}

pub async fn wlm_preview(
    State(state): State<AppState>,
    Json(request): Json<SignManifestRequest>,
) -> ApiResult<Json<Value>> {
    let value = wlm::preview_build_manifest(&state, request)
        .await
        .map_err(|error| match error {
            wlm::SignBuildError::Invalid(message) => ApiError::bad_request(message),
            wlm::SignBuildError::NotFound(message) => ApiError::not_found(message),
            wlm::SignBuildError::Internal(error) => ApiError::internal(error),
        })?;
    Ok(Json(value))
}

pub async fn wlm_sign(
    State(state): State<AppState>,
    Json(request): Json<SignManifestRequest>,
) -> ApiResult<Json<Value>> {
    let plugin_id = request.plugin_id.clone();
    let version = request.version.clone();
    let value = wlm::sign_build_manifest(&state, request)
        .await
        .map_err(|error| match error {
            wlm::SignBuildError::Invalid(message) => ApiError::bad_request(message),
            wlm::SignBuildError::NotFound(message) => ApiError::not_found(message),
            wlm::SignBuildError::Internal(error) => ApiError::internal(error),
        })?;
    let sha = value.get("sha256").and_then(Value::as_str);
    db::audit::record(
        &state.pool,
        "manifest.sign",
        "package",
        sha,
        "ok",
        Some(json!({ "pluginId": plugin_id, "version": version })),
    )
    .await;
    Ok(Json(value))
}

pub async fn packages_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let packages = db::packages::list(&state.pool)
        .await?
        .iter()
        .map(db::packages::Package::to_json)
        .collect::<Vec<_>>();
    Ok(Json(json!({ "packages": packages })))
}

pub async fn package_download(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Response> {
    let path = storage::package_path(&state.config, &sha256)
        .map_err(|_| ApiError::not_found("package not found"))?;
    download(&path, "manifest.wlm", "package not found").await
}

pub async fn package_delete(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Json<Value>> {
    let pkg = db::packages::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("package not found"))?;
    if let Ok(path) = storage::package_path(&state.config, &sha256) {
        let _ = tokio::fs::remove_file(&path).await;
    }
    db::packages::delete(&state.pool, &sha256).await?;
    db::audit::record(
        &state.pool,
        "manifest.delete",
        "package",
        Some(&sha256),
        "ok",
        Some(json!({ "pluginId": pkg.plugin_id, "version": pkg.version })),
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

pub async fn package_bundle(
    State(state): State<AppState>,
    Path(sha256): Path<String>,
) -> ApiResult<Response> {
    let pkg = db::packages::get(&state.pool, &sha256)
        .await?
        .ok_or_else(|| ApiError::not_found("package not found"))?;
    let wlm_path = storage::package_path(&state.config, &sha256)
        .map_err(|_| ApiError::not_found("package file not found"))?;
    let wlm_bytes = tokio::fs::read(&wlm_path)
        .await
        .map_err(|_| ApiError::not_found("package file not found"))?;

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();
    let mut sums = vec![format!("{sha256}  manifest.wlm")];
    let mut index_items = Vec::new();
    seen_paths.insert("manifest.wlm".into());
    entries.push(("manifest.wlm".into(), wlm_bytes));

    if let Ok(report) = serde_json::from_str::<Value>(&pkg.report_json) {
        if let Some(artifacts) = report
            .get("sizeComposition")
            .and_then(|sc| sc.get("artifacts"))
            .and_then(Value::as_array)
        {
            for item in artifacts {
                if let Some(art_sha) = item.get("sha256").and_then(Value::as_str) {
                    if let Ok(Some(artifact)) = db::artifacts::get(&state.pool, art_sha).await {
                        let archive_path =
                            artifact.relative_path.trim_start_matches('/').to_string();
                        index_items.push(json!({
                            "format": artifact.format,
                            "backend": artifact.backend,
                            "normalizedTarget": artifact.normalized_target,
                            "profileId": artifact.profile_id,
                            "sha256": artifact.sha256,
                            "sizeBytes": artifact.size_bytes,
                            "contentRelativePath": archive_path,
                        }));
                        if seen_paths.insert(archive_path.clone()) {
                            if let Ok(path) = storage::artifact_path(
                                &state.config,
                                &artifact.relative_path,
                                &artifact.sha256,
                                &artifact.format,
                            ) {
                                if let Ok(bytes) = tokio::fs::read(&path).await {
                                    sums.push(format!("{}  {}", artifact.sha256, archive_path));
                                    entries.push((archive_path, bytes));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let index_json = json!({
        "schemaVersion": 1,
        "pluginId": pkg.plugin_id,
        "version": pkg.version,
        "manifestSha256": sha256,
        "artifacts": index_items,
    });
    let index_bytes = serde_json::to_vec_pretty(&index_json)?;
    let index_sha = storage::sha256_bytes(&index_bytes);
    sums.push(format!("{index_sha}  debug/artifact-index.json"));
    entries.push(("debug/artifact-index.json".into(), index_bytes));

    entries.push(("SHA256SUMS".into(), format!("{}\n", sums.join("\n")).into_bytes()));

    let zip_bytes = tokio::task::spawn_blocking(move || -> anyhow::Result<Vec<u8>> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            for (name, data) in entries {
                writer.start_file(name, options)?;
                writer.write_all(&data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    })
    .await
    .map_err(ApiError::internal)?
    .map_err(ApiError::internal)?;

    let plugin_slug = pkg
        .plugin_id
        .as_deref()
        .unwrap_or("wasmline-plugin")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '-' })
        .collect::<String>();
    let version_slug = pkg.version.as_deref().unwrap_or("bundle");
    let disposition = format!("attachment; filename=\"{plugin_slug}-{version_slug}.zip\"");
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/zip")
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(header::CACHE_CONTROL, "no-store")
        .body(axum::body::Body::from(zip_bytes))
        .map_err(ApiError::internal)?;
    Ok(response)
}
