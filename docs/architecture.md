# wasmline-ui Architecture

## Process model

`wasmline-ui` is one Rust binary serving embedded Vue assets and the HTTP API on one port. It is an AOT build/analysis service, not a Wasm guest-instance execution platform.

```text
browser / CLI / Gradle
        │ HTTP + text SSE
        ▼
Axum router ── optional Bearer token authentication
        ├── rust-embed: web/dist
        ├── SQLite: jobs, artifacts, analyses, packages, settings
        ├── Tokio build tasks behind a job semaphore
        ├── blocking wasmtime compile subprocesses
        ├── compiler cache and content-addressed artifact files
        └── wasmparser / canonical Protobuf / Ed25519 services
```

Job submission persists an input/queued row and directly starts a Tokio task. This is not a database-polling or startup-recovered queue. Authentication protects every registered API except `/api/health`, including reads, downloads and SSE.

## Rust responsibilities

### Core

Existing `aot`, `compiler`, `manifest` and `wasm` entry points re-export their established public definitions:

- `aot/{catalog,lock,profile,target}.rs`: version/generation selection, locked compiler assets, canonical profile identity and target policy.
- `compiler/{options,process}.rs`: frozen configuration/arguments and executable verification/invocation.
- `manifest/{canonical,codec,validation,signing}.rs`: ordering, canonical encoding, validation and signature operations.
- `wasm/{model,analyze,names,size}.rs`: HTTP report models, parsing, name decoding and size aggregation.

Protobuf definitions and bundled catalog/lock resources remain unchanged.

### Server

- `api.rs`: registration of all 26 established route paths; `api/` owns functional handlers, authentication, application errors, multipart reads and downloads.
- `db.rs` / `db/`: connection, unchanged schema creation, domain SQL and row projections.
- `build.rs` / `build/`: request/record models, Protobuf conversion, execution and task lifecycle.
- `storage.rs`: hashes, content paths, legacy lookup, complete-file publication and disk-size accounting.
- `app.rs`, `assets.rs`, `daemon.rs`, `config.rs` / `config/cli.rs`: startup/stop, embedded SPA, platform service commands and CLI/runtime configuration.
- `compiler_cache.rs` / `compiler_cache/archive.rs`: locked installation/verification and extraction.
- `github.rs`, `wlm.rs` / `wlm/`: bounded integration, manifest inspection and build-record signing.

Application errors retain `{error}` and established status categories. HTTP 500 responses hide internal details; tracing retains diagnostic context. Axum extractor rejections retain their established text/status behavior.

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

Artifacts remain one shared row/file per digest. The existing upsert retains the first source job; deleting an artifact does not delete jobs. Artifact analysis reads the original input Wasm or its cached report, not compiled AOT bytes. Settings PUT stores arbitrary JSON at `settings['ui']`; it does not change the running `Config`.

## Build lifecycle

1. `POST /api/builds` reads multipart `file` and optional JSON-text `request`, validates the header/limit, persists input and a queued row.
2. A directly spawned task waits for the global semaphore and resolves bundled generations/profiles.
3. Compiler assets are verified by locked archive size/hash, executable hash/version and `compile --help` capability.
4. Target/profile units run frozen compiler arguments with per-job parallelism.
5. Outputs are hashed, stored and recorded in schema-version-1 build JSON.
6. `/api/wlm/sign` builds a canonical manifest from the record, signs with a server-only key and publishes a package through a temporary-file rename.

Queued cancellation is persisted immediately. Terminal states cannot be overwritten by later completion, cancellation takes precedence over success, and completed flags are removed. Graceful stop requests cooperative cancellation for live process-owned jobs; historical unowned rows are not rewritten.

SSE responses own their receiver and preserve persisted replay, `event: log` text, matching live events and keepalive. There are no WebSocket routes or event-ID replay cursors.

## Compatibility contract

- Profile ID hashes the same seven ordered fields and `wasmline.aot-compatibility-profile\0` domain.
- Matching uses the complete profile ID only.
- Published ranges are append-only; UI does not mutate generations/profiles.
- Frozen compilation arguments, canonical Protobuf tags/order/zero encoding and signing domains are preserved.
- Compiler asset and provenance JSON names are tested against actual immutable-resource/stored-record bytes. Displayed spelling differences must not be assumed to represent distinct wire keys.
- SQLite schema and existing record JSON remain compatible; no migration rewrites stored provenance.

## Frontend responsibilities

- `app/navigation.ts`: one page/navigation inventory; routes use lazy component imports.
- `App.vue`, `ThemeControls.vue`, navigation/theme stores: shell, left drawer/sidebar, appearance and persisted choices.
- `api/types.ts`, `api/client.ts`, `api/services.ts`, `api/sse.ts`: actual HTTP models, typed endpoint calls, authentication/errors/cancellation, JSON/FormData/Blob and chunk-safe text events.
- `composables/`: revision-owned async requests, serialized polling, log replay/reconnect, clipboard, modal focus/scroll ownership, media and selection indicators.
- `features/builds/`: form serialization/defaults and detail/action/signing behavior.
- `features/analysis/`: upload/digest/cache ownership and chart data construction. Size breakdowns use the server's `bytes` field; Wasm structural rows use `sizeBytes`.
- `components/ui/`: 26 shared exports. `WlTable.vue` owns search/sort/page/keyboard rows; `WlChart.vue` owns rendering, and `design/charts.ts` owns defaults. Chart cards expose the same data as a table and use compact values for single-point bar/pie data.
- `design/app.css`: sole CSS entry importing tokens, base, shell, layouts, components, pages, responsiveness and motion modules.
- `utils/preferences.ts`: applies only supported fields from intentionally arbitrary stored UI JSON.

A new async request aborts the previous one and rejects stale commits. Polling schedules after the previous request finishes and skips hidden/manual-pending states. Unmount clears streams, timers and listeners. Log display is limited to 10,000 lines / 2,097,152 UTF-16 code units; server-stored logs remain available through job details.

The shell and subviews remain on the left at narrow widths. Dialog/drawer focus and scroll locks have per-owner cleanup. Theme and chart behavior respect reduced motion.

## Design reference

`/reference` renders real Vue components with explicitly fixed data and no business API calls. `design-h5/` exports their actual DOM, chart PNGs and compiled CSS into a standalone guide. `design-sync.json` records names/values/hashes. The guide defaults to monochrome and does not overwrite application appearance settings.

## Verified scope and limitations

See `refactor-plan.md`, `refactor-states.md` and `refactor-rust.md` for actual checks and intentional changes. The 2026-12-21 local run verified frontend types/tests/build, Rust tests/build and isolated browser interactions.

There is no startup job recovery, compiler-process cancellation handle, per-user storage/role model or artifact reference counting. Compiler subprocesses may finish/publish after cancellation. SSE retains snapshot/subscription race and lag limitations. Online pinned-compiler downloads, successful real AOT compilation, platform-specific daemon installation and cross-platform release packaging were not exercised in this local refactor verification.
