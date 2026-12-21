//! Embedded SPA fallback and cache headers, kept separate from API registration and startup.

use axum::body::Body;
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rust_embed::RustEmbed;
use serde_json::json;

#[derive(RustEmbed)]
#[folder = "../../web/dist/"]
struct Assets;

pub(crate) async fn static_asset(uri: Uri) -> Response {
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
    // Hashed bundles can be cached forever; index.html must always be fresh so
    // a rebuilt UI is picked up immediately after upgrading or restarting.
    let cache_control = if served_path == "index.html" {
        "no-store"
    } else if served_path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else if served_path.starts_with("fonts/") {
        "public, max-age=604800"
    } else {
        "no-cache"
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime.as_ref())
        .header(header::CACHE_CONTROL, cache_control)
        .body(Body::from(content.data.into_owned()))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
