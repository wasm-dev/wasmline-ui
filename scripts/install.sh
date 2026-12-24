#!/usr/bin/env bash
set -euo pipefail

REPO="${WASMLINE_UI_REPO:-wasm-dev/wasmline-ui}"
VERSION="${WASMLINE_UI_VERSION:-latest}"
INSTALL_DIR="${WASMLINE_UI_INSTALL_DIR:-$HOME/.local/bin}"
MIRROR="${WASMLINE_UI_MIRROR:-}"
FEED_URL="${WASMLINE_UI_UPDATE_FEED_URL:-}"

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

apply_mirror() {
  local url="$1"
  if [ -n "$MIRROR" ]; then
    printf '%s/%s' "${MIRROR%/}" "$url"
  else
    printf '%s' "$url"
  fi
}

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

extract_feed_field() {
  local feed_file="$1"
  local field="$2"
  local target_key="$3"
  if command -v jq >/dev/null 2>&1; then
    if [ "$field" = "tag" ]; then
      jq -er '.tag // empty' "$feed_file" 2>/dev/null || true
    else
      jq -er --arg t "$target_key" '.assets[$t].sha256 // empty' "$feed_file" 2>/dev/null || true
    fi
    return
  fi
  if command -v python3 >/dev/null 2>&1; then
    python3 -I - "$feed_file" "$field" "$target_key" <<'PY' 2>/dev/null || true
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
if sys.argv[2] == "tag":
    print(data.get("tag", ""))
else:
    print(data.get("assets", {}).get(sys.argv[3], {}).get("sha256", ""))
PY
    return
  fi
  if [ "$field" = "tag" ]; then
    sed -n 's/.*"tag"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$feed_file" | head -n 1
  else
    awk -v key="\"${target_key}\"" '
      index($0, key) { in_target = 1; next }
      in_target && /"sha256"[[:space:]]*:/ {
        sub(/.*"sha256"[[:space:]]*:[[:space:]]*"/, "")
        sub(/".*/, "")
        print
        exit
      }
      in_target && /}/ { in_target = 0 }
    ' "$feed_file"
  fi
}

feed_sha256=""
tag=""
if [ "$VERSION" = "latest" ]; then
  feed_file="${tmp_dir}/latest.json"
  feed_ok=0

  if [ -n "$FEED_URL" ]; then
    if curl -fsSL -H 'Accept: application/json' -o "$feed_file" "$FEED_URL" 2>/dev/null; then
      feed_ok=1
    fi
  fi

  if [ "$feed_ok" -eq 0 ]; then
    github_feed_url="$(apply_mirror "https://github.com/${REPO}/releases/latest/download/latest.json")"
    if curl -fsSL -H 'Accept: application/json' -o "$feed_file" "$github_feed_url" 2>/dev/null; then
      feed_ok=1
    fi
  fi

  if [ "$feed_ok" -eq 1 ]; then
    tag="$(extract_feed_field "$feed_file" "tag" "$target")"
    if [ -n "$tag" ]; then
      feed_sha256="$(extract_feed_field "$feed_file" "sha256" "$target")"
    fi
  fi

  if [ -z "$tag" ]; then
    latest_url="$(apply_mirror "https://github.com/${REPO}/releases/latest")"
    web_resp="$(curl -fsSL -H 'Accept: application/json' -w '\n%{url_effective}' "$latest_url" 2>/dev/null || true)"
    effective_url="$(printf '%s\n' "$web_resp" | tail -n 1)"
    tag="$(printf '%s\n' "$web_resp" | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    if [ -z "$tag" ]; then
      case "$effective_url" in
        */releases/tag/*)
          tag="${effective_url##*/releases/tag/}"
          tag="${tag%%\?*}"
          tag="${tag%%#*}"
          ;;
      esac
    fi
  fi

  if [ -z "$tag" ]; then
    echo "Error: failed to resolve latest release tag for ${REPO}." >&2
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

archive_url="$(apply_mirror "${base_url}/${archive}")"
checksum_url="$(apply_mirror "${base_url}/${archive}.sha256")"

echo "Downloading wasmline-ui ${tag} (${target})..."
curl -fL --progress-bar -o "${tmp_dir}/${archive}" "$archive_url"

expected="$(printf '%s' "$feed_sha256" | tr 'A-F' 'a-f')"
case "$expected" in
  *[!0-9a-f]*|'') expected="" ;;
  *) [ "${#expected}" -eq 64 ] || expected="" ;;
esac
if [ -z "$expected" ]; then
  if curl -fsSL -o "${tmp_dir}/${archive}.sha256" "$checksum_url" 2>/dev/null; then
    expected="$(awk '{print $1; exit}' "${tmp_dir}/${archive}.sha256")"
  fi
fi

if [ -n "$expected" ]; then
  expected="$(printf '%s' "$expected" | tr 'A-F' 'a-f')"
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
