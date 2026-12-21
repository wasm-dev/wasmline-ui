use axum::extract::{Multipart, Path, State};
use axum::response::Response;
use axum::Json;
use serde_json::{json, Value};

use crate::build::SignManifestRequest;
use crate::{db, github, storage, wlm, state::AppState};
use super::download::download;
use super::error::{ApiError, ApiResult};
use super::upload::read_multipart;

pub async fn wlm_inspect(State(state): State<AppState>, multipart: Multipart) -> ApiResult<Json<Value>> {
    let input = read_multipart(multipart, Some("url")).await?;
    if let Some(file) = input.file {
        return Ok(Json(wlm::inspect_wlm_bytes(&state, &file.bytes)));
    }
    if let Some(url) = input.text.filter(|value| !value.trim().is_empty()) {
        let resolved = github::resolve_github(&state, &url).await.map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
        return Ok(Json(json!({ "source": "github", "github": resolved })));
    }
    Err(ApiError::bad_request("provide a manifest.wlm file or a GitHub URL"))
}

pub async fn wlm_sign(State(state): State<AppState>, Json(request): Json<SignManifestRequest>) -> ApiResult<Json<Value>> {
    let value = wlm::sign_build_manifest(&state, request).await.map_err(|error| match error {
        wlm::SignBuildError::Invalid(message) => ApiError::bad_request(message),
        wlm::SignBuildError::NotFound(message) => ApiError::not_found(message),
        wlm::SignBuildError::Internal(error) => ApiError::internal(error),
    })?;
    Ok(Json(value))
}

pub async fn packages_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let packages = db::packages::list(&state.pool).await?.iter().map(db::packages::Package::to_json).collect::<Vec<_>>();
    Ok(Json(json!({ "packages": packages })))
}

pub async fn package_download(State(state): State<AppState>, Path(sha256): Path<String>) -> ApiResult<Response> {
    let path = storage::package_path(&state.config, &sha256).map_err(|_| ApiError::not_found("package not found"))?;
    download(&path, "manifest.wlm", "package not found").await
}
