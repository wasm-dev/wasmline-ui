//! Outbound event webhooks with RFC 2104 HMAC-SHA256 signing and delivery history.

use std::time::{Duration, Instant};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::db::webhooks::{self, WebhookRecord};
use crate::state::AppState;

/// Computes lowercase hex HMAC-SHA256 (`RFC 2104`) without requiring an extra crate.
pub fn hmac_sha256_hex(secret: &[u8], message: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut key_block = [0u8; BLOCK_SIZE];
    if secret.len() > BLOCK_SIZE {
        let digest = Sha256::digest(secret);
        key_block[..digest.len()].copy_from_slice(&digest);
    } else {
        key_block[..secret.len()].copy_from_slice(secret);
    }
    let mut o_key_pad = [0x5cu8; BLOCK_SIZE];
    let mut i_key_pad = [0x36u8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        o_key_pad[i] ^= key_block[i];
        i_key_pad[i] ^= key_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(i_key_pad);
    inner.update(message);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(o_key_pad);
    outer.update(inner_hash);
    hex::encode(outer.finalize())
}

pub fn validate_webhook_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let parsed = url::Url::parse(trimmed).map_err(|e| format!("invalid webhook URL: {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => return Err(format!("webhook URL must use http or https, got '{other}'")),
    }
    if parsed.host_str().is_none() {
        return Err("webhook URL must include a host".into());
    }
    Ok(trimmed.to_string())
}

pub async fn deliver_one(
    state: &AppState,
    hook: &WebhookRecord,
    event: &str,
    payload: &Value,
) -> (Option<i64>, bool, Option<String>, i64) {
    if state.config.offline {
        let err = "offline mode is enabled; outbound webhooks are disabled".to_string();
        let _ = webhooks::record_delivery(&state.pool, &hook.id, event, None, false, Some(&err), 0)
            .await;
        return (None, false, Some(err), 0);
    }
    let envelope = json!({
        "event": event,
        "timestamp": crate::db::now_rfc3339(),
        "service": "wasmline-ui",
        "version": env!("CARGO_PKG_VERSION"),
        "data": payload,
    });
    let body = serde_json::to_vec(&envelope).unwrap_or_default();
    let start = Instant::now();
    let mut req = state
        .http
        .post(&hook.url)
        .timeout(Duration::from_secs(15))
        .header("Content-Type", "application/json")
        .header("X-Wasmline-Event", event)
        .body(body.clone());
    if let Some(secret) = hook.secret.as_deref().filter(|s| !s.is_empty()) {
        let sig = hmac_sha256_hex(secret.as_bytes(), &body);
        req = req.header("X-Wasmline-Signature-256", format!("sha256={sig}"));
    }
    let (status_code, ok, error) = match req.send().await {
        Ok(resp) => {
            let code = resp.status().as_u16() as i64;
            let success = resp.status().is_success();
            let err = if success {
                None
            } else {
                Some(format!("HTTP {code}"))
            };
            (Some(code), success, err)
        }
        Err(err) => (None, false, Some(err.to_string())),
    };
    let duration_ms = start.elapsed().as_millis() as i64;
    let _ = webhooks::record_delivery(
        &state.pool,
        &hook.id,
        event,
        status_code,
        ok,
        error.as_deref(),
        duration_ms,
    )
    .await;
    (status_code, ok, error, duration_ms)
}

pub fn dispatch_event(state: &AppState, event: &str, payload: Value) {
    if state.config.offline {
        return;
    }
    let state = state.clone();
    let event = event.to_string();
    tokio::spawn(async move {
        let Ok(hooks) = webhooks::list_enabled_for_event(&state.pool, &event).await else {
            return;
        };
        for hook in hooks {
            let _ = deliver_one(&state, &hook, &event, &payload).await;
        }
    });
}
