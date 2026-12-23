//! In-process HTTP regressions: no listener, real compiler asset or persistent user data.

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;

use super::router;
use crate::{db, state::{test_state, LogEvent}, storage};

fn request(method: &str, path: &str, body: Body, content_type: Option<&str>, authorized: bool) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(path);
    if authorized { builder = builder.header(header::AUTHORIZATION, "Bearer test-token"); }
    if let Some(content_type) = content_type { builder = builder.header(header::CONTENT_TYPE, content_type); }
    builder.body(body).unwrap()
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn file_part(bytes: &[u8]) -> Vec<u8> {
    let mut body = b"--test\r\nContent-Disposition: form-data; name=\"file\"; filename=\"input.wasm\"\r\nContent-Type: application/octet-stream\r\n\r\n".to_vec();
    body.extend_from_slice(bytes);
    body.extend_from_slice(b"\r\n");
    body
}

const MULTIPART: &str = "multipart/form-data; boundary=test";

#[tokio::test]
async fn every_registered_api_except_health_requires_the_token() {
    let app = router(test_state().await);
    let routes = [
        ("GET", "/api/status"), ("GET", "/api/catalog"), ("POST", "/api/catalog/validate"),
        ("GET", "/api/profiles"), ("GET", "/api/compilers"), ("GET", "/api/compilers/downloads"),
        ("POST", "/api/compilers/profile/install"), ("POST", "/api/compilers/profile/cancel"), ("DELETE", "/api/compilers/profile"), ("GET", "/api/matrix"),
        ("GET", "/api/builds"), ("POST", "/api/builds"), ("GET", "/api/builds/id"),
        ("GET", "/api/builds/id/logs/stream"), ("POST", "/api/builds/id/cancel"), ("POST", "/api/builds/id/retry"),
        ("DELETE", "/api/builds/id"), ("GET", "/api/builds/id/bundle"), ("POST", "/api/builds/batch"),
        ("GET", "/api/presets"), ("POST", "/api/presets"), ("PUT", "/api/presets/id"), ("DELETE", "/api/presets/id"),
        ("GET", "/api/artifacts"), ("GET", "/api/artifacts/digest"), ("DELETE", "/api/artifacts/digest"),
        ("GET", "/api/artifacts/digest/download"), ("GET", "/api/analyses"), ("POST", "/api/analyze/wasm"),
        ("POST", "/api/analyze/artifact/digest"), ("GET", "/api/analysis/digest"),
        ("GET", "/api/analysis/digest/disasm"),
        ("GET", "/api/analysis/digest/disasm/export"),
        ("GET", "/api/analysis/digest/functions/0/disasm"),
        ("POST", "/api/diff/wasm"), ("POST", "/api/diff/wasm/upload"), ("POST", "/api/diff/builds"),
        ("POST", "/api/diff/manifests"), ("POST", "/api/diff/manifests/upload"),
        ("POST", "/api/wlm/inspect"), ("POST", "/api/wlm/preview"), ("POST", "/api/wlm/sign"),
        ("GET", "/api/wlm/packages"), ("DELETE", "/api/wlm/packages/digest"),
        ("GET", "/api/wlm/packages/digest/download"), ("GET", "/api/wlm/packages/digest/bundle"),
        ("GET", "/api/keys/trusted"), ("POST", "/api/keys/trusted"), ("DELETE", "/api/keys/trusted/hex"),
        ("POST", "/api/keys/generate"),
        ("GET", "/api/webhooks"), ("POST", "/api/webhooks"), ("PUT", "/api/webhooks/id"),
        ("DELETE", "/api/webhooks/id"), ("POST", "/api/webhooks/id/test"), ("GET", "/api/webhooks/id/deliveries"),
        ("GET", "/api/audit"), ("GET", "/api/metrics"), ("GET", "/api/matrix/export"),
        ("POST", "/api/github/resolve"),
        ("GET", "/api/settings"), ("PUT", "/api/settings"),
        ("GET", "/api/service"), ("GET", "/api/service/logs"), ("PUT", "/api/service/config"),
        ("POST", "/api/service/restart"), ("POST", "/api/service/daemon"),
        ("GET", "/api/maintenance/storage"), ("POST", "/api/maintenance/cleanup"),
        ("GET", "/api/maintenance/backup"), ("POST", "/api/maintenance/restore"),
        ("GET", "/api/changelog"),
        ("GET", "/api/update/check"), ("POST", "/api/update/apply"),
        ("POST", "/api/update/start"), ("GET", "/api/update/progress"), ("POST", "/api/update/cancel"),
    ];
    for (method, path) in routes {
        let response = app.clone().oneshot(request(method, path, Body::empty(), None, false)).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
        assert_eq!(json_body(response).await, json!({ "error": "unauthorized" }));
    }
    let response = app.oneshot(request("GET", "/api/health", Body::empty(), None, false)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["service"], "wasmline-ui");
}

#[tokio::test]
async fn unknown_api_paths_do_not_return_the_spa() {
    let response = router(test_state().await).oneshot(request("GET", "/api/not-a-route", Body::empty(), None, false)).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_body(response).await, json!({ "error": "not found" }));
}

#[tokio::test]
async fn compiler_assets_keep_the_literal_digest_field() {
    let response = router(test_state().await).oneshot(request("GET", "/api/compilers", Body::empty(), None, true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert!(body["assets"][0]["executableSha256"].as_str().unwrap().len() == 64);
    assert!(body["assets"][0]["profileId"].as_str().unwrap().starts_with("sha256:"));
}

#[tokio::test]
async fn settings_put_persists_global_ui_json_without_changing_runtime_config() {
    let state = test_state().await;
    let app = router(state.clone());
    let value = json!({ "theme": "dark", "offline": false });
    let response = app.clone().oneshot(request("PUT", "/api/settings", Body::from(value.to_string()), Some("application/json"), true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, json!({ "ok": true, "ui": value }));
    assert!(state.config.offline);
    let response = app.oneshot(request("GET", "/api/settings", Body::empty(), None, true)).await.unwrap();
    let body = json_body(response).await;
    assert_eq!(body["ui"], value);
    assert_eq!(body["service"]["offline"], true);
}

#[tokio::test]
async fn multipart_missing_file_and_invalid_build_wasm_keep_bad_request_errors() {
    let app = router(test_state().await);
    let response = app.clone().oneshot(request("POST", "/api/analyze/wasm", Body::from("--test--\r\n"), Some(MULTIPART), true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await, json!({ "error": "multipart field 'file' is required" }));
    let mut body = file_part(b"not wasm");
    body.extend_from_slice(b"--test--\r\n");
    let response = app.oneshot(request("POST", "/api/builds", Body::from(body), Some(MULTIPART), true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(json_body(response).await, json!({ "error": "uploaded file is not a WebAssembly binary" }));
}

#[tokio::test]
async fn shared_multipart_reader_keeps_last_file_and_upload_limit() {
    let app = router(test_state().await);
    let first = b"\0asm\x01\0\0\0";
    let second = b"\0asm\x01\0\0\0\0\x02\x01x";
    let mut body = file_part(first);
    body.extend_from_slice(&file_part(second));
    body.extend_from_slice(b"--test--\r\n");
    let response = app.clone().oneshot(request("POST", "/api/analyze/wasm", Body::from(body), Some(MULTIPART), true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["wasm"]["sha256"], storage::sha256_bytes(second));

    let mut body = file_part(&vec![0; 8192]);
    body.extend_from_slice(b"--test--\r\n");
    let response = app.oneshot(request("POST", "/api/analyze/wasm", Body::from(body), Some(MULTIPART), true)).await.unwrap();
    assert!(response.status().is_client_error());
}

#[tokio::test]
async fn manifest_file_precedes_url_even_when_network_is_offline() {
    let mut body = file_part(b"not a manifest");
    body.extend_from_slice(b"--test\r\nContent-Disposition: form-data; name=\"url\"\r\n\r\nhttps://github.com/example/repo\r\n--test--\r\n");
    let response = router(test_state().await).oneshot(request("POST", "/api/wlm/inspect", Body::from(body), Some(MULTIPART), true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["valid"], false);
    assert!(body.get("github").is_none());
}

#[tokio::test]
async fn artifact_analysis_uses_original_cached_input_not_aot_bytes() {
    let state = test_state().await;
    let bytes = b"\0asm\x01\0\0\0";
    let wasm = wasmline_ui_core::wasm::analyze_wasm(bytes).unwrap();
    let size = wasmline_ui_core::wasm::build_size_analysis(&wasm);
    db::analyses::store(&state.pool, &wasm.sha256, &serde_json::to_string(&wasm).unwrap(), &serde_json::to_string(&size).unwrap()).await.unwrap();
    let output = crate::build::CompiledOutputRecord {
        requested_target: "pulley64".into(), normalized_target: "pulley64".into(),
        format: wasmline_ui_proto::ArtifactFormat::Pwasm,
        artifact_backend: Some(wasmline_ui_core::EngineKind::Pulley),
        aot_compatibility_profile_id: None, operating_system: None, architecture: "pulley64".into(),
        pointer_width: 64, cpu_feature_profile: None, sha256: "a".repeat(64), size_bytes: 12,
        content_relative_path: "missing-aot-file.pwasm".into(),
    };
    db::artifacts::store(&state.pool, "missing-job", &wasm.sha256, &output).await.unwrap();
    let response = router(state).oneshot(request("POST", &format!("/api/analyze/artifact/{}", output.sha256), Body::empty(), None, true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["wasm"]["sha256"], wasm.sha256);
    assert_eq!(body["artifacts"][0]["sha256"], output.sha256);
    assert_eq!(body["artifacts"][0]["ratioToInput"], 1.5);
}

#[tokio::test]
async fn log_stream_replays_persisted_text_then_filters_live_broadcasts() {
    let state = test_state().await;
    db::jobs::insert(&state.pool, "job", "in.wasm", &"a".repeat(64), 8, "{}").await.unwrap();
    db::jobs::append_log(&state.pool, "job", "persisted", "time").await.unwrap();
    let response = router(state.clone()).oneshot(request("GET", "/api/builds/job/logs/stream", Body::empty(), None, true)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/event-stream");
    for (idx, (job_id, line)) in [("other", "excluded"), ("job", "live")].into_iter().enumerate() {
        state
            .logs_tx
            .send(LogEvent {
                job_id: job_id.into(),
                seq: (idx + 2) as i64,
                line: line.into(),
                timestamp: "time".into(),
                done: None,
            })
            .unwrap();
    }
    // No task owns a sender here; dropping the test state closes the live stream.
    drop(state);
    let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    assert!(text.contains("event: log\ndata: persisted\nid: 1\n\n"));
    assert!(text.contains("event: log\ndata: live\nid: 3\n\n"));
    assert!(!text.contains("excluded"));
}

#[tokio::test]
async fn missing_jobs_and_idempotent_cancel_keep_existing_statuses() {
    let app = router(test_state().await);
    for (method, path, status) in [
        ("GET", "/api/builds/absent", StatusCode::NOT_FOUND),
        ("POST", "/api/builds/absent/retry", StatusCode::BAD_REQUEST),
        ("POST", "/api/builds/absent/cancel", StatusCode::OK),
    ] {
        let response = app.clone().oneshot(request(method, path, Body::empty(), None, true)).await.unwrap();
        assert_eq!(response.status(), status);
        let body = json_body(response).await;
        if status == StatusCode::OK { assert_eq!(body, json!({ "ok": true })); } else { assert!(body["error"].is_string()); }
    }
}

#[tokio::test]
async fn update_endpoints_respect_offline_mode() {
    let app = router(test_state().await);
    let check = app
        .clone()
        .oneshot(request("GET", "/api/update/check", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(check.status(), StatusCode::BAD_REQUEST);
    assert!(json_body(check).await["error"].as_str().unwrap().contains("offline"));

    let apply = app
        .oneshot(request(
            "POST",
            "/api/update/apply",
            Body::from("{}"),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(apply.status(), StatusCode::BAD_REQUEST);
    assert!(json_body(apply).await["error"].as_str().unwrap().contains("offline"));
}

#[tokio::test]
async fn maintenance_storage_and_cleanup_clear_analysis_cache_and_reject_bad_targets() {
    let state = test_state().await;
    db::analyses::store(&state.pool, &"a".repeat(64), "{\"ok\":true}", "{\"totalBytes\":8}")
        .await
        .unwrap();
    let app = router(state.clone());

    let storage_resp = app
        .clone()
        .oneshot(request("GET", "/api/maintenance/storage", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(storage_resp.status(), StatusCode::OK);
    let storage_json = json_body(storage_resp).await;
    assert_eq!(storage_json["database"]["analysisCount"], 1);
    assert!(storage_json["database"]["analysisBytes"].as_i64().unwrap() > 0);

    let bad = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/maintenance/cleanup",
            Body::from(json!({ "targets": ["unknownTarget"] }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(bad.status(), StatusCode::BAD_REQUEST);

    let cleanup_resp = app
        .oneshot(request(
            "POST",
            "/api/maintenance/cleanup",
            Body::from(json!({ "targets": ["analysisCache", "vacuumDb"] }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(cleanup_resp.status(), StatusCode::OK);
    let body = json_body(cleanup_resp).await;
    assert_eq!(body["ok"], true);
    assert_eq!(body["storage"]["database"]["analysisCount"], 0);
    assert!(body["freedBytes"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn service_endpoints_inspect_validate_and_persist_endpoint_config() {
    let temp = std::env::temp_dir().join(format!("wasmline-ui-service-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temp).unwrap();
    let mut state = test_state().await;
    let mut cfg = (*state.config).clone();
    cfg.data_dir = temp.clone();
    state.config = std::sync::Arc::new(cfg);
    let app = router(state.clone());

    let get_resp = app
        .clone()
        .oneshot(request("GET", "/api/service", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(get_resp.status(), StatusCode::OK);
    let info = json_body(get_resp).await;
    assert_eq!(info["host"], "127.0.0.1");
    assert_eq!(info["port"], 8787);
    assert_eq!(info["pendingRestart"], false);

    // Reject invalid host or port 0
    let bad_port = app
        .clone()
        .oneshot(request(
            "PUT",
            "/api/service/config",
            Body::from(json!({ "host": "127.0.0.1", "port": 0 }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(bad_port.status(), StatusCode::BAD_REQUEST);

    let bad_host = app
        .clone()
        .oneshot(request(
            "PUT",
            "/api/service/config",
            Body::from(json!({ "host": "not a valid host", "port": 8788 }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(bad_host.status(), StatusCode::BAD_REQUEST);

    // Save same endpoint without restarting succeeds and persists server.json
    let save_resp = app
        .clone()
        .oneshot(request(
            "PUT",
            "/api/service/config",
            Body::from(json!({ "host": "localhost", "port": 8787, "restart": false }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(save_resp.status(), StatusCode::OK);
    let saved_json = json_body(save_resp).await;
    assert_eq!(saved_json["ok"], true);
    assert_eq!(saved_json["host"], "127.0.0.1");
    assert_eq!(saved_json["port"], 8787);
    assert!(temp.join("server.json").is_file());

    // Reject unsupported daemon action
    let bad_daemon = app
        .oneshot(request(
            "POST",
            "/api/service/daemon",
            Body::from(json!({ "action": "bogus" }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(bad_daemon.status(), StatusCode::BAD_REQUEST);
    let _ = std::fs::remove_dir_all(&temp);
}

#[tokio::test]
async fn keys_presets_webhooks_audit_metrics_and_backup_endpoints_work_end_to_end() {
    let state = test_state().await;
    let app = router(state.clone());

    // 1. Keygen + trusted key registry
    let gen_resp = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/keys/generate",
            Body::from(json!({ "label": "CI Key", "trustPublicKey": true }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(gen_resp.status(), StatusCode::OK);
    let generated = json_body(gen_resp).await;
    let pub_hex = generated["publicKeyHex"].as_str().unwrap().to_string();
    assert_eq!(pub_hex.len(), 64);
    assert_eq!(generated["seedHex"].as_str().unwrap().len(), 64);
    assert_eq!(generated["trusted"], true);

    let keys_resp = app
        .clone()
        .oneshot(request("GET", "/api/keys/trusted", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(keys_resp.status(), StatusCode::OK);
    let keys_body = json_body(keys_resp).await;
    assert!(keys_body["keys"]
        .as_array()
        .unwrap()
        .iter()
        .any(|k| k["publicKeyHex"] == pub_hex));

    // 2. Build presets CRUD
    let preset_resp = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/presets",
            Body::from(
                json!({
                    "name": "Mobile Release",
                    "description": "Android + Pulley",
                    "config": { "targets": ["pulley64", "aarch64-android"] }
                })
                .to_string(),
            ),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(preset_resp.status(), StatusCode::OK);
    let preset = json_body(preset_resp).await;
    let preset_id = preset["id"].as_str().unwrap().to_string();

    // Duplicate preset name is rejected with 409 Conflict
    let dup_preset_resp = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/presets",
            Body::from(
                json!({
                    "name": "mobile release",
                    "description": "duplicate",
                    "config": { "targets": ["pulley64"] }
                })
                .to_string(),
            ),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(dup_preset_resp.status(), StatusCode::CONFLICT);

    // Updating the same preset by ID succeeds
    let update_preset_resp = app
        .clone()
        .oneshot(request(
            "PUT",
            &format!("/api/presets/{preset_id}"),
            Body::from(
                json!({
                    "name": "Mobile Release",
                    "description": "Updated Android + Pulley",
                    "config": { "targets": ["pulley64", "aarch64-android", "x86_64-linux"] }
                })
                .to_string(),
            ),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(update_preset_resp.status(), StatusCode::OK);
    let updated_preset = json_body(update_preset_resp).await;
    assert_eq!(updated_preset["description"], "Updated Android + Pulley");

    // 3. Webhooks CRUD + secret redaction + offline test ping
    let hook_resp = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/webhooks",
            Body::from(
                json!({
                    "name": "CI Hook",
                    "url": "https://example.com/hook",
                    "secret": "top-secret-value",
                    "events": ["build.succeeded"]
                })
                .to_string(),
            ),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(hook_resp.status(), StatusCode::OK);
    let hook = json_body(hook_resp).await;
    assert_eq!(hook["hasSecret"], true);
    assert!(hook.get("secret").is_none());
    let hook_id = hook["id"].as_str().unwrap().to_string();

    let ping_resp = app
        .clone()
        .oneshot(request(
            "POST",
            &format!("/api/webhooks/{hook_id}/test"),
            Body::from("{}"),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(ping_resp.status(), StatusCode::OK);
    assert_eq!(json_body(ping_resp).await["ok"], false);

    // 4. Backup export & restore
    let backup_resp = app
        .clone()
        .oneshot(request("GET", "/api/maintenance/backup", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(backup_resp.status(), StatusCode::OK);
    let backup = json_body(backup_resp).await;
    assert_eq!(backup["presets"].as_array().unwrap().len(), 1);
    assert_eq!(backup["trustedKeys"].as_array().unwrap().len(), 1);

    // 5. Metrics (JSON & Prometheus) + Matrix Export
    let metrics_json = app
        .clone()
        .oneshot(request("GET", "/api/metrics", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(metrics_json.status(), StatusCode::OK);
    assert!(json_body(metrics_json).await["pid"].as_u64().unwrap() > 0);

    let metrics_prom = app
        .clone()
        .oneshot(request("GET", "/api/metrics?format=prometheus", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(metrics_prom.status(), StatusCode::OK);
    let prom_text = String::from_utf8(to_bytes(metrics_prom.into_body(), 16384).await.unwrap().to_vec()).unwrap();
    assert!(prom_text.contains("wasmline_ui_uptime_seconds"));

    let matrix_csv = app
        .clone()
        .oneshot(request("GET", "/api/matrix/export?format=csv", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(matrix_csv.status(), StatusCode::OK);
    let csv_text = String::from_utf8(to_bytes(matrix_csv.into_body(), 16384).await.unwrap().to_vec()).unwrap();
    assert!(csv_text.starts_with("generation,backend,wasmtime_version"));

    // 6. Audit logs captured previous mutations
    let audit_resp = app
        .clone()
        .oneshot(request("GET", "/api/audit?limit=20", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(audit_resp.status(), StatusCode::OK);
    let entries = json_body(audit_resp).await["entries"].as_array().unwrap().len();
    assert!(entries >= 3);

    // 7. Clean up created preset & key
    let del_preset = app
        .clone()
        .oneshot(request("DELETE", &format!("/api/presets/{preset_id}"), Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(del_preset.status(), StatusCode::OK);
    let del_key = app
        .oneshot(request("DELETE", &format!("/api/keys/trusted/{pub_hex}"), Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(del_key.status(), StatusCode::OK);
}

#[tokio::test]
async fn startup_recovery_and_job_delete_and_diff_and_hmac_work() {
    let state = test_state().await;
    // Orphan queued job gets recovered cleanly
    db::jobs::insert(&state.pool, "orphan-job", "a.wasm", &"1".repeat(64), 16, "{}")
        .await
        .unwrap();
    let recovered = db::jobs::recover_interrupted_jobs(&state.pool).await.unwrap();
    assert_eq!(recovered, 1);
    let recovered_job = db::jobs::get(&state.pool, "orphan-job").await.unwrap().unwrap();
    assert_eq!(recovered_job.status, "failed");

    let app = router(state.clone());
    // Diff two jobs
    db::jobs::insert(&state.pool, "job-b", "b.wasm", &"2".repeat(64), 32, "{}")
        .await
        .unwrap();
    let diff_resp = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/diff/builds",
            Body::from(json!({ "leftJobId": "orphan-job", "rightJobId": "job-b" }).to_string()),
            Some("application/json"),
            true,
        ))
        .await
        .unwrap();
    assert_eq!(diff_resp.status(), StatusCode::OK);
    assert_eq!(json_body(diff_resp).await["inputSize"]["delta"], 16);

    // Deleting active job returns 409; deleting failed job returns 200
    let conflict = app
        .clone()
        .oneshot(request("DELETE", "/api/builds/job-b", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(conflict.status(), StatusCode::CONFLICT);

    let deleted = app
        .clone()
        .oneshot(request("DELETE", "/api/builds/orphan-job", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::OK);

    // Verify RFC 2104 HMAC-SHA256 known test vector
    // Key = "key", Data = "The quick brown fox jumps over the lazy dog"
    assert_eq!(
        crate::webhooks::hmac_sha256_hex(b"key", b"The quick brown fox jumps over the lazy dog"),
        "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    );

    // Verify constant-time token check
    assert!(crate::api::auth::constant_time_eq(b"secret", b"secret"));
    assert!(!crate::api::auth::constant_time_eq(b"secret", b"secreT"));
    assert!(!crate::api::auth::constant_time_eq(b"secret", b"short"));
}

#[tokio::test]
async fn changelog_endpoint_returns_bundled_version_history() {
    let app = router(test_state().await);
    let resp = app
        .oneshot(request("GET", "/api/changelog", Body::empty(), None, true))
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = json_body(resp).await;
    let releases = body["releases"].as_array().unwrap();
    assert!(releases.iter().any(|item| item["tagName"] == "v1.0.0"));
    assert!(releases.iter().any(|item| item["tagName"] == "v0.1.0"));
}
