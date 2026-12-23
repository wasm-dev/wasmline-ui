//! One HTTP route inventory; functional modules own extractors and response composition.
//! All registered APIs except health pass through the same Bearer-token middleware.

mod analysis;
mod artifacts;
mod audit;
mod auth;
mod builds;
mod catalog;
mod compilers;
mod diff;
mod download;
pub(crate) mod error;
mod integrations;
pub(crate) mod keys;
mod maintenance;
mod manifests;
mod observability;
mod presets;
mod service;
mod settings;
mod status;
mod update;
mod upload;
mod webhooks;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, HeaderValue};
use axum::routing::{delete, get, post, put};
use axum::{middleware, Router};
use tower_http::compression::CompressionLayer;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/api/status", get(status::status))
        .route("/api/metrics", get(observability::metrics))
        .route("/api/catalog", get(catalog::catalog))
        .route("/api/catalog/validate", post(catalog::catalog_validate))
        .route("/api/profiles", get(catalog::profiles))
        .route("/api/compilers", get(compilers::compilers_list))
        .route("/api/compilers/downloads", get(compilers::compiler_downloads))
        .route("/api/compilers/{profile_id}/install", post(compilers::compiler_install))
        .route("/api/compilers/{profile_id}/cancel", post(compilers::compiler_cancel))
        .route("/api/compilers/{profile_id}", delete(compilers::compiler_delete))
        .route("/api/matrix", get(catalog::matrix))
        .route("/api/matrix/export", get(catalog::matrix_export))
        .route("/api/builds", get(builds::builds_list).post(builds::build_create))
        .route("/api/builds/batch", post(builds::build_batch_create))
        .route("/api/builds/{id}", get(builds::build_get).delete(builds::build_delete))
        .route("/api/builds/{id}/bundle", get(builds::build_bundle))
        .route("/api/builds/{id}/logs/stream", get(builds::build_logs_stream))
        .route("/api/builds/{id}/cancel", post(builds::build_cancel))
        .route("/api/builds/{id}/retry", post(builds::build_retry))
        .route("/api/presets", get(presets::presets_list).post(presets::presets_create))
        .route("/api/presets/{id}", put(presets::presets_update).delete(presets::presets_delete))
        .route("/api/artifacts", get(artifacts::artifacts_list))
        .route("/api/artifacts/{sha256}", get(artifacts::artifact_get).delete(artifacts::artifact_delete))
        .route("/api/artifacts/{sha256}/download", get(artifacts::artifact_download))
        .route("/api/analyses", get(analysis::analyses_list))
        .route("/api/analyze/wasm", post(analysis::analyze_upload))
        .route("/api/analyze/artifact/{sha256}", post(analysis::analyze_artifact))
        .route("/api/analysis/{sha256}", get(analysis::analysis_get))
        .route("/api/analysis/{sha256}/disasm", get(analysis::analysis_module_disasm))
        .route(
            "/api/analysis/{sha256}/disasm/export",
            get(analysis::analysis_module_disasm_export),
        )
        .route(
            "/api/analysis/{sha256}/functions/{index}/disasm",
            get(analysis::analysis_function_disasm),
        )
        .route("/api/diff/wasm", post(diff::diff_wasm))
        .route("/api/diff/wasm/upload", post(diff::diff_wasm_upload))
        .route("/api/diff/builds", post(diff::diff_builds))
        .route("/api/diff/manifests", post(diff::diff_manifests))
        .route("/api/diff/manifests/upload", post(diff::diff_manifests_upload))
        .route("/api/wlm/inspect", post(manifests::wlm_inspect))
        .route("/api/wlm/preview", post(manifests::wlm_preview))
        .route("/api/wlm/sign", post(manifests::wlm_sign))
        .route("/api/wlm/packages", get(manifests::packages_list))
        .route("/api/wlm/packages/{sha256}", delete(manifests::package_delete))
        .route("/api/wlm/packages/{sha256}/download", get(manifests::package_download))
        .route("/api/wlm/packages/{sha256}/bundle", get(manifests::package_bundle))
        .route("/api/keys/trusted", get(keys::trusted_keys_list).post(keys::trusted_keys_add))
        .route("/api/keys/trusted/{public_key_hex}", delete(keys::trusted_keys_delete))
        .route("/api/keys/generate", post(keys::keys_generate))
        .route("/api/webhooks", get(webhooks::webhooks_list).post(webhooks::webhooks_create))
        .route("/api/webhooks/{id}", put(webhooks::webhooks_update).delete(webhooks::webhooks_delete))
        .route("/api/webhooks/{id}/test", post(webhooks::webhooks_test))
        .route("/api/webhooks/{id}/deliveries", get(webhooks::webhooks_deliveries))
        .route("/api/audit", get(audit::audit_list))
        .route("/api/github/resolve", post(integrations::github_resolve))
        .route("/api/settings", get(settings::settings_get).put(settings::settings_put))
        .route("/api/service", get(service::service_get))
        .route("/api/service/logs", get(observability::service_logs))
        .route("/api/service/config", put(service::service_config_put))
        .route("/api/service/restart", post(service::service_restart))
        .route("/api/service/daemon", post(service::service_daemon))
        .route("/api/maintenance/storage", get(maintenance::storage_overview))
        .route("/api/maintenance/cleanup", post(maintenance::cleanup))
        .route("/api/maintenance/backup", get(maintenance::backup_export))
        .route("/api/maintenance/restore", post(maintenance::backup_restore))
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
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::REFERRER_POLICY,
            HeaderValue::from_static("same-origin"),
        ))
        .with_state(state)
}

#[cfg(test)]
mod tests;
