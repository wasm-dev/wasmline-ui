"""Build latest.json from the final archives, not from the unpacked executables."""

import hashlib
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path


TARGETS = {
    "x86_64-unknown-linux-gnu": "tar.gz",
    "aarch64-unknown-linux-gnu": "tar.gz",
    "aarch64-apple-darwin": "tar.gz",
    "x86_64-apple-darwin": "tar.gz",
    "x86_64-pc-windows-msvc": "zip",
}


def release_feed(repo: str, tag: str, directory: Path, notes: str) -> dict:
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?", tag):
        raise ValueError(f"Invalid release tag: {tag}")

    assets = {}
    for target, extension in TARGETS.items():
        name = f"wasmline-ui-{tag}-{target}.{extension}"
        archive = directory / name
        size = archive.stat().st_size
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        checksum = (directory / f"{name}.sha256").read_text(encoding="utf-8-sig").split()
        if (
            not size
            or len(checksum) < 2
            or checksum[0].lower() != digest
            or checksum[1].lstrip("*") != name
        ):
            raise ValueError(f"Empty archive or invalid checksum for {name}")
        assets[target] = {"assetName": name, "size": size, "sha256": digest}

    return {
        "schemaVersion": 1,
        "repository": repo,
        "tag": tag,
        "version": tag[1:],
        "publishedAt": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "releaseNotes": notes.strip(),
        "assets": assets,
    }


if __name__ == "__main__":
    _, repository, release_tag, dist, changelog = sys.argv
    feed = release_feed(repository, release_tag, Path(dist), Path(changelog).read_text(encoding="utf-8"))
    print(json.dumps(feed, ensure_ascii=False, indent=2))
