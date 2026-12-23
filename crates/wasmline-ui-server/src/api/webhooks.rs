use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use super::error::{ApiError, ApiResult};
use crate::state::AppState;
use crate::{db, webhooks};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertWebhookRequest {
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub secret: Option<String>,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

pub async fn webhooks_list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let items: Vec<Value> = db::webhooks::list(&state.pool)
        .await?
        .iter()
        .map(db::webhooks::WebhookRecord::to_public_json)
        .collect();
    Ok(Json(json!({ "webhooks": items })))
}

pub async fn webhooks_create(
    State(state): State<AppState>,
    Json(req): Json<UpsertWebhookRequest>,
) -> ApiResult<Json<Value>> {
    let name = req.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(ApiError::bad_request(
            "webhook name must be between 1 and 80 characters",
        ));
    }
    let url = webhooks::validate_webhook_url(&req.url).map_err(ApiError::bad_request)?;
    let id = uuid::Uuid::new_v4().to_string();
    let secret = req
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let hook =
        db::webhooks::upsert(&state.pool, &id, name, &url, secret, &req.events, req.enabled)
            .await?;
    db::audit::record(
        &state.pool,
        "webhook.create",
        "webhook",
        Some(&hook.id),
        "ok",
        Some(json!({ "name": hook.name, "url": hook.url })),
    )
    .await;
    Ok(Json(hook.to_public_json()))
}

pub async fn webhooks_update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertWebhookRequest>,
) -> ApiResult<Json<Value>> {
    let name = req.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(ApiError::bad_request(
            "webhook name must be between 1 and 80 characters",
        ));
    }
    let url = webhooks::validate_webhook_url(&req.url).map_err(ApiError::bad_request)?;
    let secret = req
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let hook =
        db::webhooks::upsert(&state.pool, &id, name, &url, secret, &req.events, req.enabled)
            .await?;
    db::audit::record(
        &state.pool,
        "webhook.update",
        "webhook",
        Some(&hook.id),
        "ok",
        Some(json!({ "name": hook.name, "enabled": hook.enabled })),
    )
    .await;
    Ok(Json(hook.to_public_json()))
}

pub async fn webhooks_delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let deleted = db::webhooks::delete(&state.pool, &id).await?;
    if !deleted {
        return Err(ApiError::not_found("webhook not found"));
    }
    db::audit::record(&state.pool, "webhook.delete", "webhook", Some(&id), "ok", None).await;
    Ok(Json(json!({ "ok": true })))
}

pub async fn webhooks_test(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let hook = db::webhooks::get(&state.pool, &id)
        .await?
        .ok_or_else(|| ApiError::not_found("webhook not found"))?;
    let (status_code, ok, error, duration_ms) = webhooks::deliver_one(
        &state,
        &hook,
        "webhook.test",
        &json!({ "webhookId": hook.id, "name": hook.name, "message": "Test ping from wasmline-ui" }),
    )
    .await;
    Ok(Json(json!({
        "ok": ok,
        "statusCode": status_code,
        "error": error,
        "durationMs": duration_ms,
    })))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DeliveriesQuery {
    pub limit: Option<i64>,
}

pub async fn webhooks_deliveries(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<DeliveriesQuery>,
) -> ApiResult<Json<Value>> {
    let deliveries =
        db::webhooks::list_deliveries(&state.pool, &id, query.limit.unwrap_or(50)).await?;
    Ok(Json(json!({ "deliveries": deliveries })))
}
