# wasmline-ui Architecture

## Process model

`wasmline-ui` is one Rust binary serving embedded Vue assets and the HTTP API on one port (default `127.0.0.1:3475` with automatic occupied-port fallback), plus headless CLI subcommands for local and CI scripting.

```text
browser / CLI / Gradle
        │ HTTP (gzip + security headers) + SSE (Last-Event-ID + done)
        ▼
Axum router ── constant-time Bearer token authentication
        ├── rust-embed: web/dist (tree-shaken lazy ECharts)
        ├── SQLite (WAL + busy_timeout + indexes):
        │     jobs, job_logs, artifacts, analyses, packages, settings,
        │     build_presets, trusted_keys, webhooks, webhook_deliveries, audit_logs
        ├── Tokio build tasks behind a job semaphore + cancellable/timed-out subprocesses
        ├── AOT artifact reuse cache + singleflight streaming compiler cache
        ├── Outbound HMAC-SHA256 webhook dispatcher + audit logger + Prometheus metrics
        └── wasmparser (preflight + call graph + disasm + diff) / canonical Protobuf / Ed25519
```

Authentication protects every registered API except `/api/health`, including reads, downloads, metrics, and SSE. At startup, any orphaned `queued`/`running` rows from a prior unclean crash are marked `failed` (`interrupted by server restart`) so active-job counters and maintenance cleanups never deadlock.

## Rust responsibilities

### Core (`crates/wasmline-ui-core`)

- `aot/{catalog,lock,profile,target}.rs`: semver (`alpha < beta < rc < stable`) & half-open range generation selection, locked compiler assets, canonical profile identity, and target policy.
- `compiler/{options,process}.rs`: frozen `wasmline-aot-v1` configuration/arguments and executable verification/invocation.
- `manifest/{canonical,codec,validation,signing}.rs`: ordering, canonical Protobuf encoding, validation, Ed25519 keypair/public-key helpers, and domain-separated signature operations.
- `wasm/{model,analyze,names,size,preflight,disasm}.rs`: Core Module & Component Model parsing (with imported-function index offset, nested module scope accumulation, DataSection string extraction, direct operator feature & call-graph extraction), pre-flight AOT compatibility checks, `RawAbiMetadata` derivation, and on-demand function disassembly.
- `diff.rs`: deterministic structural & size diffing for Wasm binaries.

### Server (`crates/wasmline-ui-server`)

- `api.rs` & `api/`: single route inventory covering status, metrics (JSON & Prometheus), catalog/matrix/export, compilers, builds (single, batch, bundle, delete, cancel, retry, SSE logs), presets, artifacts (with referencing jobs/packages), Wasm analyses/history/disasm, 3-way diff (`wasm`, `builds`, `manifests`), manifests (inspect, dry-run preview, sign, delete, bundle), trusted keys & Ed25519 keygen, webhooks & deliveries, audit logs, service/daemon/logs, maintenance (storage, cleanup incl. `orphanArtifacts`, JSON backup/restore), changelog, and streaming self-update.
- `db.rs` & `db/`: WAL-enabled SQLite connection, additive schema + secondary indexes, normalized `job_logs`, and domain query modules.
- `build/`: `tokio::process::Command` cancellable/timed-out AOT compilation, verified `(inputSha256, normalizedTarget, profileId)` artifact cache reuse (opt-out via `forceRebuild`), and webhook/SSE termination notifications.
- `compiler_cache.rs`: per-asset singleflight lock, shared-archive cancel resolution, streaming-to-disk SHA-256 hashing, host-scoped GitHub token auth, and optional download mirror support.
- `webhooks.rs`: RFC 2104 HMAC-SHA256 (`X-Wasmline-Signature-256`) outbound event notifications with persisted delivery history.
- `cli_ops.rs`: headless CLI commands (`analyze`, `inspect`, `diff`, `keygen`, `compilers`, `gc`).

## Frontend responsibilities (`web/`)

- **29 shared UI components** under `web/src/components/ui/`, including `WlCommandPalette` (`Ctrl/Cmd+K`, `?` shortcuts, `g <key>` chords), `WlTable` (`searchFields` for hidden digest/Profile search), `WlChart` (lazy tree-shaken `echarts/core` synced with user font & size), `WlChartCard` (PNG export + accessible data table), `WlToast` (stacked semantic notifications), and left-aligned `WlSidebar` / `WlVerticalTabs` at all breakpoints.
- **Global workflows**: `GlobalDropOverlay` smart `.wasm`/`.wlm` file routing, `useTabQuery` URL `?tab=` deep-linking, client-side 8-byte Wasm header pre-check, Build Presets, Batch Builds, Log Search/Wrap/Export, Release Bundle `.zip` downloads, Manifest Dry-run Preview, Wasm Pre-flight Diagnostics / Strings / Disassembly / 3-way Diff, Trusted Key Manager & Keygen, Webhooks, Audit Log, and Observability panels.
- **Design reference**: `/reference` and `design-h5/` remain synchronized via `python3 -I design-h5/sync.py` and `design-sync.json`.
