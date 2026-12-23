#!/usr/bin/env bash
set -euo pipefail

REPO="${WASMLINE_UI_REPO:-wasm-dev/wasmline-ui}"
VERSION="${WASMLINE_UI_VERSION:-latest}"
INSTALL_DIR="${WASMLINE_UI_INSTALL_DIR:-$HOME/.local/bin}"
MIRROR="${WASMLINE_UI_MIRROR:-}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Error: required command '$1' not found." >&2
    exit 1
  fi
}

need_cmd curl
need_cmd tar

os="$(uname -s)"
arch="$(uname -m)"

case "${os}:${arch}" in
  Linux:x86_64|Linux:amd64)
    target="x86_64-unknown-linux-gnu"
    ;;
  Linux:aarch64|Linux:arm64)
    target="aarch64-unknown-linux-gnu"
    ;;
  Darwin:arm64|Darwin:aarch64)
    target="aarch64-apple-darwin"
    ;;
  Darwin:x86_64)
    target="x86_64-apple-darwin"
    ;;
  *)
    echo "Error: unsupported platform ${os}/${arch}. Prebuilt binaries are available for Linux x86_64/aarch64, macOS arm64/x86_64, and Windows x86_64." >&2
    exit 1
    ;;
esac

if [ "$VERSION" = "latest" ]; then
  api_url="https://api.github.com/repos/${REPO}/releases/latest"
  tag="$(curl -fsSL -H 'Accept: application/vnd.github+json' "$api_url" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"
  if [ -z "$tag" ]; then
    echo "Error: failed to resolve latest release tag from ${api_url}" >&2
    exit 1
  fi
else
  case "$VERSION" in
    v*|V*) tag="$VERSION" ;;
    *) tag="v$VERSION" ;;
  esac
fi

archive="wasmline-ui-${tag}-${target}.tar.gz"
base_url="https://github.com/${REPO}/releases/download/${tag}"

apply_mirror() {
  local url="$1"
  if [ -n "$MIRROR" ]; then
    printf '%s/%s' "${MIRROR%/}" "$url"
  else
    printf '%s' "$url"
  fi
}

archive_url="$(apply_mirror "${base_url}/${archive}")"
checksum_url="$(apply_mirror "${base_url}/${archive}.sha256")"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

echo "Downloading wasmline-ui ${tag} (${target})..."
curl -fL --progress-bar -o "${tmp_dir}/${archive}" "$archive_url"

if curl -fsSL -o "${tmp_dir}/${archive}.sha256" "$checksum_url" 2>/dev/null; then
  expected="$(awk '{print $1; exit}' "${tmp_dir}/${archive}.sha256")"
  if [ -n "$expected" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      actual="$(sha256sum "${tmp_dir}/${archive}" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
      actual="$(shasum -a 256 "${tmp_dir}/${archive}" | awk '{print $1}')"
    else
      actual=""
    fi
    if [ -n "$actual" ] && [ "$actual" != "$expected" ]; then
      echo "Error: SHA-256 mismatch for ${archive} (expected ${expected}, got ${actual})." >&2
      exit 1
    fi
    echo "SHA-256 verified."
  fi
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "${tmp_dir}/${archive}" -C "$tmp_dir" wasmline-ui
chmod +x "${tmp_dir}/wasmline-ui"
mv -f "${tmp_dir}/wasmline-ui" "${INSTALL_DIR}/wasmline-ui"

echo "Installed wasmline-ui ${tag} -> ${INSTALL_DIR}/wasmline-ui"

# Sync & restart an active user daemon if present.
if [ "$os" = "Linux" ] && command -v systemctl >/dev/null 2>&1; then
  if systemctl --user is-active --quiet wasmline-ui.service 2>/dev/null; then
    "${INSTALL_DIR}/wasmline-ui" daemon install >/dev/null 2>&1 || systemctl --user restart wasmline-ui.service || true
    echo "Restarted user service wasmline-ui.service."
  fi
elif [ "$os" = "Darwin" ] && command -v launchctl >/dev/null 2>&1; then
  if launchctl list dev.wasmline.ui >/dev/null 2>&1; then
    "${INSTALL_DIR}/wasmline-ui" daemon restart >/dev/null 2>&1 || true
    echo "Restarted launchd service dev.wasmline.ui."
  fi
fi

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *)
    echo ""
    echo "Note: add ${INSTALL_DIR} to your PATH:"
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac

echo ""
echo "Run:"
echo "  wasmline-ui web              # start UI at http://127.0.0.1:3475"
echo "  wasmline-ui daemon install   # run as background service with autostart"
