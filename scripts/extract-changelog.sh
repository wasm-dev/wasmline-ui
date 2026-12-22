#!/usr/bin/env bash
# Extract release notes for a specific version tag (e.g. v1.0.5) from
# changelog/<major>/<minor>/<version>.md (with fallback to legacy CHANGELOG.md).
set -euo pipefail

tag="${1:-}"
if [ -z "$tag" ]; then
    echo "Usage: $0 <tag>" >&2
    exit 2
fi

version="${tag#v}"
version="${version#V}"
core="${version%%-*}"
IFS='.' read -r major minor _patch <<< "$core"

if [ -z "${major:-}" ] || [ -z "${minor:-}" ]; then
    echo "Invalid semantic version tag: $tag" >&2
    exit 1
fi

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd "$script_dir/.." && pwd)
per_version_file="$repo_root/changelog/$major/$minor/$version.md"

if [ -f "$per_version_file" ]; then
    awk '
        NR == 1 && /^#[[:space:]]+/ { next }
        { lines[++n] = $0 }
        END {
            s = 1
            while (s <= n && lines[s] ~ /^[[:space:]]*$/) s++
            while (n >= s && lines[n] ~ /^[[:space:]]*$/) n--
            for (i = s; i <= n; i++) print lines[i]
        }
    ' "$per_version_file"
    exit 0
fi

changelog_file="$repo_root/changelog/$major/$minor/CHANGELOG.md"
if [ ! -f "$changelog_file" ]; then
    echo "Changelog file not found: $per_version_file" >&2
    exit 1
fi

awk -v target="v$version" -v bare="$version" '
    /^##[[:space:]]+/ {
        heading = $0
        sub(/^##[[:space:]]+/, "", heading)
        sub(/[[:space:]]+.*$/, "", heading)
        if (found) {
            exit
        }
        if (heading == target || heading == bare) {
            found = 1
            next
        }
    }
    found { print }
' "$changelog_file" | awk '
    NF { seen = 1 }
    seen { lines[++n] = $0 }
    END {
        while (n > 0 && lines[n] ~ /^[[:space:]]*$/) n--
        for (i = 1; i <= n; i++) print lines[i]
    }
'
