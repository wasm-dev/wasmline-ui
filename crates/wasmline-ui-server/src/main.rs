mod api;
mod build;
mod compiler_cache;
mod config;
mod db;
mod github;
mod state;
mod wlm;

use std::net::SocketAddr;

use axum::body::Body;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{middleware, Json, Router};
use clap::Parser;
use rust_embed::RustEmbed;
use serde_json::json;

use crate::config::{Cli, Config};
use crate::state::AppState;

#[derive(RustEmbed)]
#[folder = "../../web/dist/"]
struct Assets;

async fn static_asset(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("api/") {
        return (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response();
    }
    let candidate = if path.is_empty() { "index.html" } else { path };
    let (content, served_path) = match Assets::get(candidate) {
        Some(content) => (content, candidate),
        None => match Assets::get("index.html") {
            Some(content) => (content, "index.html"),
            None => return (StatusCode::NOT_FOUND, "wasmline-ui web assets are not built").into_response(),
        },
    };
    let mime = mime_guess::from_path(served_path)
        .first_or_else(|| mime_guess::mime::TEXT_HTML_UTF_8);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime.as_ref())
        .body(Body::from(content.data.into_owned()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", url]).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "wasmline_ui=info,tower_http=info".into()),
        )
        .init();

    let cli = Cli::parse();
    let config = Config::from_cli(cli);
    let address: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let open = config.open;
    let state = AppState::new(config.clone()).await?;

    let protected = Router::new()
        .route("/api/status", get(api::status))
        .route("/api/catalog", get(api::catalog))
        .route("/api/catalog/validate", post(api::catalog_validate))
        .route("/api/profiles", get(api::profiles))
        .route("/api/compilers", get(api::compilers_list))
        .route("/api/compilers/{profile_id}/install", post(api::compiler_install))
        .route("/api/compilers/{profile_id}", axum::routing::delete(api::compiler_delete))
        .route("/api/matrix", get(api::matrix))
        .route("/api/builds", get(api::builds_list).post(api::build_create))
        .route("/api/builds/{id}", get(api::build_get))
        .route("/api/builds/{id}/logs/stream", get(api::build_logs_stream))
        .route("/api/builds/{id}/cancel", post(api::build_cancel))
        .route("/api/builds/{id}/retry", post(api::build_retry))
        .route("/api/artifacts", get(api::artifacts_list))
        .route("/api/artifacts/{sha256}", get(api::artifact_get).delete(api::artifact_delete))
        .route("/api/artifacts/{sha256}/download", get(api::artifact_download))
        .route("/api/analyze/wasm", post(api::analyze_upload))
        .route("/api/analyze/artifact/{sha256}", post(api::analyze_artifact))
        .route("/api/analysis/{sha256}", get(api::analysis_get))
        .route("/api/wlm/inspect", post(api::wlm_inspect))
        .route("/api/wlm/sign", post(api::wlm_sign))
        .route("/api/wlm/packages", get(api::packages_list))
        .route("/api/wlm/packages/{sha256}/download", get(api::package_download))
        .route("/api/github/resolve", post(api::github_resolve))
        .route("/api/settings", get(api::settings_get).put(api::settings_put))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            api::auth_middleware,
        ));

    let app = Router::new()
        .route("/api/health", get(api::health))
        .merge(protected)
        .fallback(static_asset)
        .layer(DefaultBodyLimit::max(state.config.max_upload_bytes))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(address).await?;
    let url = format!("http://{address}/");
    println!("wasmline-ui listening on {url}");
    if open {
        open_browser(&url);
    }
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
