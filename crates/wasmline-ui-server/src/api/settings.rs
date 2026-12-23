use axum::{extract::State, Json};
use serde_json::{json, Value};

use super::error::ApiResult;
use crate::state::AppState;

pub async fn settings_get(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let stored = crate::db::settings::read_ui(&state.pool).await?;
    let ui_settings: Value = stored
        .and_then(|value| serde_json::from_str(&value).ok())
        .unwrap_or_else(|| json!({}));
    let trusted_key_count = crate::wlm::collect_trusted_keys(&state, &[]).await.len();
    Ok(Json(json!({
        "service": {
            "name": "wasmline-ui",
            "version": env!("CARGO_PKG_VERSION"),
            "host": state.config.host,
            "port": state.config.port,
            "buildHost": state.config.build_host,
            "offline": state.config.offline,
            "authEnabled": state.config.auth_token.is_some(),
            "signingConfigured": state.config.signing_key.is_some(),
            "trustedKeyCount": trusted_key_count,
        },
        "paths": {
            "wasmlineHome": state.config.wasmline_home,
            "dataDir": state.config.data_dir,
            "cacheDir": state.config.cache_dir,
            "artifactsDir": state.config.artifacts_dir,
            "packagesDir": state.config.packages_dir,
        },
        "ui": ui_settings,
    })))
}

pub async fn settings_put(
    State(state): State<AppState>,
    Json(value): Json<Value>,
) -> ApiResult<Json<Value>> {
    crate::db::settings::write_ui(&state.pool, &serde_json::to_string(&value)?).await?;
    crate::db::audit::record(&state.pool, "settings.update", "settings", None, "ok", None).await;
    Ok(Json(json!({ "ok": true, "ui": value })))
}
