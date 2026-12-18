# wasmline-ui Architecture

## Process model

`wasmline-ui` is a single Rust binary that serves the embedded Vue 3 frontend and the HTTP API on one port.

```text
browser / CLI / Gradle
        │ HTTP + SSE
        ▼
Axum router ── Bearer token middleware (optional)
        │
        ├── static assets (rust-embed: web/dist)
        ├── SQLite (sqlx): jobs, artifacts, analyses, packages, settings
        ├── build worker: wasmtime compile subprocess + content-addressed store
        ├── compiler cache: $WASMLINE_HOME/toolchains/wasmtime/compiler-assets
        └── analyzer: wasmparser (core module / component), prost manifest parsing
```

## Storage layout

```text
$WASMLINE_HOME/                        default ~/.wasmline
├── toolchains/wasmtime/compiler-assets/sha256/{2}/{archiveSha}/{buildHost}/
└── ui/
    ├── wasmline-ui.sqlite
    ├── jobs/{jobId}/input.wasm
    ├── artifacts/sha256/{2}/{sha256}.{cwasm|pwasm|wasm}
    └── packages/{sha256}.wlm
```

## Build pipeline

1. `POST /api/builds` saves the uploaded wasm and creates a queued job.
2. Worker resolves generations/profiles using bundled `aot-compatibility.json` and
   `aot-compatibility-lock.json`.
3. Compiler assets are downloaded from the lock URLs, verified by archive size and
   SHA-256, extracted, and verified again by executable SHA-256, `wasmtime --version`
   and `wasmtime compile --help`.
4. Each target/profile unit runs the frozen `AotCompileOptions::compiler_arguments`
   under a concurrency limit.
5. Outputs are hashed, stored content-addressed, and recorded in `jobs.record_json`.
6. `POST /api/wlm/sign` builds a canonical `WasmlineManifest`, signs an Ed25519
   envelope over the domain-separated payload, and stores `manifest.wlm`.

## Compatibility contract

- Profile ID = `sha256` over the canonical seven profile fields with the domain
  prefix `wasmline.aot-compatibility-profile\0`.
- Loader/runtime matching is exact profile ID matching only.
- Published catalog ranges are append-only; validation rejects profile ID mismatch
  and invalid generation sequences.

## Frontend

- `design-h5/` is the standalone visual reference (zero-dependency single HTML).
- `web/` consumes the same `--wl-*` tokens and `wl-*` classes from `web/src/design/app.css`.
- `WlChart.vue` wraps ECharts and re-themes from CSS variables on palette/tone change.
- `WlDataTable.vue` provides sorting, filtering, pagination and dynamic cell slots.
