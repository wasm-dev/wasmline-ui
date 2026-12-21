# Rust refactor delivery

Status: implemented in the shared working tree; the latest authorized Rust workspace test run compiled successfully and passed all 20 core and 31 server tests. Scope is `crates/**` and this report only. Frontend, reference pages and other documentation are owned by the coordinator. No dependencies were installed, real compiler assets downloaded, real user data changed, services installed, commits created or branches pushed. No formatter or separate build command was run by the Rust worker.

## Changed modules

### Core library

The original `aot.rs`, `compiler.rs`, `manifest.rs` and `wasm.rs` remain compatibility entry points. Existing public definitions are re-exported; callers can keep their original module and crate-root imports.

- `crates/wasmline-ui-core/src/aot/{catalog,lock,profile,target}.rs`: catalog/version/generation selection; locked compiler assets and bindings; canonical profile identity and matrix resolution; target normalization and artifact naming.
- `crates/wasmline-ui-core/src/compiler/{options,process}.rs`: frozen options/descriptor/arguments separated from executable verification, version parsing and compiler invocation.
- `crates/wasmline-ui-core/src/manifest/{canonical,codec,validation,signing}.rs`: ordering and target labels; canonical Protobuf writer/decoder; envelope and manifest validation; keys, domain-separated signatures and signature inspection.
- `crates/wasmline-ui-core/src/wasm/{model,analyze,names,size}.rs`: report types; existing parser/feature collection; custom name decoding; size aggregation. `wasm::is_wasm_binary` shares the existing eight-byte header predicate with server uploads and execution.

These are implementation moves, not replacements of compatibility or cryptographic algorithms.

### Server

- `src/api.rs`: sole registration point for all 26 existing HTTP paths, including health. Functional handlers are under `src/api/{status,catalog,compilers,builds,artifacts,analysis,manifests,integrations,settings}.rs`.
- `src/api/{auth,error,upload,download}.rs`: unchanged Bearer parsing; shared application errors; one multipart reader; shared binary attachment responses. `src/api/tests.rs` drives the router in-process.
- `src/db.rs` and `src/db/{jobs,artifacts,analyses,packages,settings,stats}.rs`: connection/migration, SQL and row projections. Handlers and build execution no longer embed SQL. Schema creation statements are unchanged.
- `src/build.rs` and `src/build/{model,record,lifecycle,execute}.rs`: existing JSON records/requests; Protobuf conversion and artifact grouping; task submission/status/cancel/shutdown ownership; compiler-unit execution. Submission and retry use the same submit operation.
- `src/storage.rs`: shared byte/file hashing, content-store paths, legacy artifact fallback, complete-file publication and disk-size reporting. Compiler cache and signing use the same filesystem helpers where applicable.
- `src/main.rs`, `src/app.rs`, `src/assets.rs`, `src/daemon.rs`, `src/config.rs`, `src/config/cli.rs`, `src/state.rs`: CLI dispatch, startup/stop, embedded SPA, platform service commands, runtime configuration, argument declarations and process-local shared state.
- `src/compiler_cache.rs`, `src/compiler_cache/archive.rs`: locked installation/verification policy separated from the existing TAR/ZIP extraction implementation.
- `src/github.rs`: retains its bounded integration flow, with offline enforcement and removal of an unused error-string helper.
- `src/wlm.rs`, `src/wlm/{inspect,signing}.rs`: inspection and signing services, independent of HTTP extraction. Signing errors are mapped to the existing HTTP status categories.
- `crates/wasmline-ui-server/Cargo.toml`: enables the existing Tower dependency's `util` feature for in-process tests. No dependency version changed.

Server paths above are relative to `crates/wasmline-ui-server/`.

## Preserved contracts

- Same HTTP paths and methods, request fields, list wrappers, download names/content type and application error field `{error}`. All registered APIs except `/api/health` remain token-protected, including reads and SSE.
- SSE remains text `event: log`. Persisted lines replay first; live broadcasts retain job filtering, line trimming and keep-alives. No WebSocket protocol was introduced.
- SQLite tables/columns and schema-version-1 build records remain compatible. Settings PUT writes global `settings['ui']` JSON, not runtime `Config`.
- Artifact bytes remain shared and SHA-256-addressed. The existing upsert policy retains the first `source_job`; analysis uses the original input Wasm or its cached report, never AOT bytes. Deleting an artifact does not delete jobs.
- Profile IDs still hash the same seven ordered fields and domain. Full-ID matching, generation selection, target restrictions and frozen compiler argument order remain unchanged.
- Canonical manifest field tags, nested/map ordering, zero-value encoding, format-1/2 decoding and signing domain/algorithm remain unchanged. Private signing keys still come only from server configuration.
- Compiler archive size/hash, executable hash/version/capability checks, extraction restrictions, offline restrictions and GitHub URL/response/time/redirect limits were not relaxed.

### Literal digest keys

The compiler key shown as `executableSha256` and the mechanically constructed camelCase key are byte-for-byte identical in the actual source and immutable lock: both are the same 16-byte name. The provenance key shown as `compilerExecutableSha256` and its constructed camelCase name are likewise the same 24-byte name. There are not two independent fields in either case. The earlier claim that these spellings caused an existing bundled-lock deserialization failure was incorrect and is withdrawn.

Explicit canonical serde renames retain the existing key names; redundant identical aliases were removed. Tests compare the complete serialized compiler asset with the immutable resource object and round-trip the existing seven-field provenance object and schema-version-1 BuildRecord. No new HTTP field, duplicate key, resource edit or persisted-record migration is introduced.

The unnecessary provenance projection/cleanup helpers were removed. In the initial refactor, cleanup removed the required field because both key constants were equal; the follow-up tests exposed this introduced defect. Job reads now return the stored JSON directly, and signing deserializes the BuildRecord directly without removing its provenance digest. Regression tests verify both semantic record equality and unchanged stored `record_json` bytes.

## Intentional behavior fixes

1. Internal application errors retain HTTP 500 and `{error}`, but return `internal server error`; diagnostic context is traced on the server rather than sent to browsers.
2. SSE responses own their broadcast receiver. The detached broadcast-to-mpsc task that could remain waiting after disconnection is removed.
3. Queued cancellation becomes visible immediately. Terminal status cannot be overwritten by later worker completion; cancellation flags are released at finalization, and a final cancellation takes precedence over success. Absent/completed cancellation remains idempotent.
4. Graceful stop closes the submission gate, requests cooperative cancellation and marks only live process-owned jobs cancelled, retaining logs/records/artifacts. Historical unowned rows are untouched.
5. GitHub resolution previously ignored `Config.offline`; it now rejects before any network request.
6. Content IDs and stored download/delete paths cannot escape their configured stores. Valid leading-slash metadata and content-addressed fallback remain supported. Existing out-of-store symlinks are rejected.
7. Package overwrite is published through a sibling temporary file/rename, instead of exposing a partially written manifest. Existing artifact reuse and package overwrite behavior are retained.
8. PID publication follows successful listener binding and is cleaned up on subsequent exits. IPv6 listen addresses are bracketed correctly.
9. Compiler failure formatting no longer appends a stray `#` character.
10. Custom-name LEB128 decoding rejects a sixth byte or overflowing fifth byte instead of shifting a u32 by 35 and panicking. Valid-input name behavior is unchanged.

## Added regression coverage

- Core: compiler-key identity and complete immutable-asset JSON round-trip, exact profile/build-host lookup, complete frozen argument vector, exact canonical tags/zero values, map/variant ordering, both signing domains, omitted legacy algorithm, header boundary, malformed name LEB128 and size-report fields/sorting.
- HTTP: all 28 protected methods plus public health, unknown API fallback, compiler literal key, settings persistence, missing/invalid/duplicate uploads and upload limit, manifest file-over-URL precedence, original-input artifact analysis, persisted/live SSE filtering and existing missing-job/cancel/retry statuses.
- Server helpers: application error redaction, attachment headers/bytes, terminal status protection, cancellation/shutdown ownership, persisted record preservation, canonical provenance field/BuildRecord round-trip, artifact sharing/upsert policy, storage layout/fallback, atomic publication/hash, Unix symlink boundaries, IPv6 and GitHub offline/URL restrictions.

HTTP/database tests use one in-memory SQLite connection and offline test state. Filesystem tests create and remove their own fresh UUID-named temporary directories. They do not download or execute a real compiler.

## Intentionally unchanged and remaining limitations

`wasmline-ui-proto/src/lib.rs`, core catalog/lock resources, the `core/src/lib.rs` re-export layout and the server embedding build script are unchanged. Protobuf definitions are already a compact contract surface; moving/redefining their tags or discriminants would add compatibility risk without reducing implementation duplication. Published catalog history and compiler pins remain append-only.

There is still no recovered DB queue, guest-execution platform or compiler-process cancellation handle. A running compiler can complete or publish content after cancellation; cancellation does not prove subprocess termination. Abrupt termination does not recover historical jobs. SSE still has no replay cursor/event IDs: snapshot-to-subscription races and lagged broadcast loss remain, and connected streams can delay graceful HTTP draining. Artifact metadata is still one row per digest, not a many-to-many provenance/reference-counting model. Wasm/component accounting and feature inference were not redesigned. Axum's own extractor rejection responses retain their previous formats/statuses; shared `ApiError` covers application errors.

## Verification handoff

Before Rust-test authorization, only source reading, searches and read-only Git/diff comparisons ran. Static comparisons found no route-path additions/removals, no missing declared module files, no removed existing core public definitions, an identical SQLite migration body and identical bodies for 33 selected moved compatibility/signing/compiler/size functions. These remain source observations, separate from the test results below.

The coordinator's initial workspace run compiled but failed one core test: `compiler_digest_reads_literal_and_ordinary_keys_and_emits_literal` incorrectly expected the same actual key to be absent. After correction, the worker ran the authorized command twice:

```sh
cargo test --manifest-path /mnt/hdd/develop/github/wasmline-ui/Cargo.toml --workspace
```

1. First worker run: compilation succeeded; core 20 passed; server 29 passed and 2 failed. The provenance tests exposed another incorrect same-key absence expectation and the cleanup helper's removal of a required field.
2. Final worker run after the directly related fixes: exit success; core **20 passed, 0 failed**; server **31 passed, 0 failed**. Proto and core/proto documentation targets completed successfully with zero tests.

**No formatter, separate build command, application startup or browser check was run by this worker.** The workspace test command performed its required test compilation against the coordinator's stable `web/dist`. Release compilation, platform-specific daemon branches and real-browser verification remain with the coordinator; no result for those operations is claimed here.
