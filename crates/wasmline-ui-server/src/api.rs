//! One HTTP route inventory; functional modules own extractors and response composition.
//! All registered APIs except health pass through the same Bearer-token middleware.

mod analysis;
mod artifacts;
mod auth;
mod builds;
mod catalog;
mod compilers;
mod download;
pub(crate) mod error;
mod integrations;
mod maintenance;
mod manifests;
mod service;
mod settings;
mod status;
mod update;
mod upload;

use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use axum::{middleware, Router};

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/api/status", get(status::status))
        .route("/api/catalog", get(catalog::catalog))
        .route("/api/catalog/validate", post(catalog::catalog_validate))
        .route("/api/profiles", get(catalog::profiles))
        .route("/api/compilers", get(compilers::compilers_list))
        .route("/api/compilers/downloads", get(compilers::compiler_downloads))
        .route("/api/compilers/{profile_id}/install", post(compilers::compiler_install))
        .route("/api/compilers/{profile_id}/cancel", post(compilers::compiler_cancel))
        .route("/api/compilers/{profile_id}", axum::routing::delete(compilers::compiler_delete))
        .route("/api/matrix", get(catalog::matrix))
        .route("/api/builds", get(builds::builds_list).post(builds::build_create))
        .route("/api/builds/{id}", get(builds::build_get))
        .route("/api/builds/{id}/logs/stream", get(builds::build_logs_stream))
        .route("/api/builds/{id}/cancel", post(builds::build_cancel))
        .route("/api/builds/{id}/retry", post(builds::build_retry))
        .route("/api/artifacts", get(artifacts::artifacts_list))
        .route("/api/artifacts/{sha256}", get(artifacts::artifact_get).delete(artifacts::artifact_delete))
        .route("/api/artifacts/{sha256}/download", get(artifacts::artifact_download))
        .route("/api/analyze/wasm", post(analysis::analyze_upload))
        .route("/api/analyze/artifact/{sha256}", post(analysis::analyze_artifact))
        .route("/api/analysis/{sha256}", get(analysis::analysis_get))
        .route("/api/wlm/inspect", post(manifests::wlm_inspect))
        .route("/api/wlm/sign", post(manifests::wlm_sign))
        .route("/api/wlm/packages", get(manifests::packages_list))
        .route("/api/wlm/packages/{sha256}/download", get(manifests::package_download))
        .route("/api/github/resolve", post(integrations::github_resolve))
        .route("/api/settings", get(settings::settings_get).put(settings::settings_put))
        .route("/api/service", get(service::service_get))
        .route("/api/service/config", axum::routing::put(service::service_config_put))
        .route("/api/service/restart", post(service::service_restart))
        .route("/api/service/daemon", post(service::service_daemon))
        .route("/api/maintenance/storage", get(maintenance::storage_overview))
        .route("/api/maintenance/cleanup", post(maintenance::cleanup))
        .route("/api/changelog", get(update::changelog_history))
        .route("/api/update/check", get(update::update_check))
        .route("/api/update/apply", post(update::update_apply))
        .route("/api/update/start", post(update::update_start))
        .route("/api/update/progress", get(update::update_progress))
        .route("/api/update/cancel", post(update::update_cancel))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::auth_middleware,
        ));

    Router::new()
        .route("/api/health", get(status::health))
        .merge(protected)
        .fallback(crate::assets::static_asset)
        .layer(DefaultBodyLimit::max(state.config.max_upload_bytes))
        .with_state(state)
}

#[cfg(test)]
mod tests;
