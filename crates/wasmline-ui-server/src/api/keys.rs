use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use wasmline_ui_core::manifest::{keypair_from_seed, validate_public_key_hex};

use super::error::{ApiError, ApiResult};
use crate::db;
use crate::state::AppState;

pub async fn trusted_keys_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let mut keys = Vec::new();
    for raw in &state.config.trusted_public_keys {
        keys.push(json!({
            "publicKeyHex": raw.trim().to_ascii_lowercase(),
            "keyId": null,
            "label": "CLI / Environment",
            "createdAt": state.started_at.to_rfc3339(),
            "source": "config",
        }));
    }
    let db_keys = db::keys::list(&state.pool).await?;
    for item in db_keys {
        keys.push(serde_json::to_value(item)?);
    }
    Ok(Json(json!({
        "signingConfigured": state.config.signing_key.is_some(),
        "keys": keys,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddTrustedKeyRequest {
    pub public_key_hex: String,
    #[serde(default)]
    pub key_id: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
}

pub async fn trusted_keys_add(
    State(state): State<AppState>,
    Json(req): Json<AddTrustedKeyRequest>,
) -> ApiResult<Json<Value>> {
    let normalized = validate_public_key_hex(&req.public_key_hex)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let label = req
        .label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Trusted public key");
    let key_id = req
        .key_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let saved = db::keys::upsert(&state.pool, &normalized, key_id, label).await?;
    db::audit::record(
        &state.pool,
        "keys.trust_add",
        "key",
        Some(&normalized),
        "ok",
        Some(json!({ "label": label, "keyId": key_id })),
    )
    .await;
    Ok(Json(serde_json::to_value(saved)?))
}

pub async fn trusted_keys_delete(
    State(state): State<AppState>,
    Path(public_key_hex): Path<String>,
) -> ApiResult<Json<Value>> {
    let normalized = public_key_hex.trim().to_ascii_lowercase();
    let deleted = db::keys::delete(&state.pool, &normalized).await?;
    if !deleted {
        return Err(ApiError::not_found(
            "trusted key not found in database (keys configured via CLI/env cannot be deleted via API)",
        ));
    }
    db::audit::record(
        &state.pool,
        "keys.trust_delete",
        "key",
        Some(&normalized),
        "ok",
        None,
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GenerateKeyRequest {
    pub label: Option<String>,
    pub key_id: Option<String>,
    pub trust_public_key: Option<bool>,
}

pub fn generate_random_seed() -> [u8; 32] {
    // Combine two CSPRNG UUIDv4 values (32 random bytes backed by OS getrandom).
    let a = *uuid::Uuid::new_v4().as_bytes();
    let b = *uuid::Uuid::new_v4().as_bytes();
    let mut seed = [0u8; 32];
    seed[..16].copy_from_slice(&a);
    seed[16..].copy_from_slice(&b);
    seed
}

/// Generates a fresh Ed25519 keypair. The private seed is returned ONCE and is NEVER stored
/// in SQLite or logged; optionally registers only the derived public key in `trusted_keys`.
pub async fn keys_generate(
    State(state): State<AppState>,
    Json(req): Json<GenerateKeyRequest>,
) -> ApiResult<Json<Value>> {
    let seed = generate_random_seed();
    let (seed_hex, public_key_hex) = keypair_from_seed(seed);
    let key_id = req
        .key_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("key-{}", &public_key_hex[..8]));
    let label = req
        .label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Generated Ed25519 key");

    let mut trusted = false;
    if req.trust_public_key.unwrap_or(false) {
        db::keys::upsert(&state.pool, &public_key_hex, Some(&key_id), label).await?;
        trusted = true;
    }

    db::audit::record(
        &state.pool,
        "keys.generate",
        "key",
        Some(&public_key_hex),
        "ok",
        Some(json!({ "keyId": key_id, "trusted": trusted })),
    )
    .await;

    Ok(Json(json!({
        "algorithm": "Ed25519",
        "keyId": key_id,
        "publicKeyHex": public_key_hex,
        "seedHex": seed_hex,
        "trusted": trusted,
        "envHint": format!("WASMLINE_UI_SIGNING_KEY={seed_hex}"),
        "cliHint": format!("wasmline-ui web --signing-key {seed_hex}"),
    })))
}
