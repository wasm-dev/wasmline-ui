<p align="center">
  <img src="web/public/brand-icon.png" alt="wasmline-ui" width="76" height="76" />
</p>

<h1 align="center">wasmline-ui</h1>

<p align="center">
  <b>English</b> | <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  Single-binary web workbench for <a href="https://github.com/wasm-dev/wasmline">wasmline</a>: AOT builds (<code>.cwasm</code> / <code>.pwasm</code>), compatibility matrix queries, <code>manifest.wlm</code> signing and inspection, and WebAssembly binary analysis.
</p>

## Preview

<p align="center">
  <img src="docs/images/overview-light.png" alt="wasmline-ui Overview (Light)" width="100%" />
</p>

<p align="center">
  <img src="docs/images/matrix-dark.png" alt="wasmline-ui Compatibility Matrix (Dark)" width="100%" />
</p>

## Install

### Linux / macOS (recommended)

Installs to `~/.local/bin/wasmline-ui`, verifies SHA-256 checksums, and supports in-app and CLI self-updates:

```bash
curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

With a GitHub download mirror prefix:

```bash
WASMLINE_UI_MIRROR=https://ghfast.top/ curl -fsSL https://raw.githubusercontent.com/wasm-dev/wasmline-ui/main/scripts/install.sh | bash
```

### Docker

```bash
docker run -d --name wasmline-ui -p 3475:3475 -v wasmline-data:/data ghcr.io/wasm-dev/wasmline-ui:latest
```

### Windows / Prebuilt Archives

Download the release archive for your target from [GitHub Releases](https://github.com/wasm-dev/wasmline-ui/releases/latest) (for example `wasmline-ui-v1.1.4-x86_64-pc-windows-msvc.zip`) and extract `wasmline-ui`.

### Arch Linux (AUR)

```bash
yay -S wasmline-ui-bin
```

Installed under `/usr/bin/wasmline-ui` and upgraded through `yay -Syu`.

## Usage

```bash
# Start HTTP server and open browser (default http://127.0.0.1:3475; falls back to an available port if 3475 is occupied)
wasmline-ui web

# Bind 0.0.0.0 with an auto-generated Bearer token saved to <data-dir>/web.token
wasmline-ui web --lan --no-open

# Manage user background service (Linux: systemd --user, macOS: launchd)
wasmline-ui daemon install
wasmline-ui daemon status
wasmline-ui daemon restart

# Update user-local binary in place
wasmline-ui update

# Probe local server health
wasmline-ui status
```

Common flags and environment variables: `--host` (`WASMLINE_UI_HOST`), `--port` (`WASMLINE_UI_PORT`), `--token` (`WASMLINE_UI_TOKEN`), `--signing-key` (`WASMLINE_UI_SIGNING_KEY`), `--github-token` (`WASMLINE_UI_GITHUB_TOKEN`), `--offline` (`WASMLINE_UI_OFFLINE`). Run `wasmline-ui serve --help` for the full list.

## Build From Source

```bash
cd web && npm ci && npm run build && cd ..
cargo run -p wasmline-ui-server --release -- web --no-open
```

## Documentation

- Architecture: [docs/architecture.md](docs/architecture.md)
- Changelog: [changelog/1/0/CHANGELOG.md](changelog/1/0/CHANGELOG.md) · [changelog/0/1/CHANGELOG.md](changelog/0/1/CHANGELOG.md)
- License: [Apache-2.0](Cargo.toml)
