from __future__ import annotations

from pathlib import Path
from typing import Any

from .artifact_digest import artifact_digest
from .check_tokenizer_hash import check_tokenizer_hash
from .load_manifest import load_manifest
from .manifest_error import ManifestError
from .validate_coverage import validate_coverage
from .validate_identity import validate_identity


def verify_manifest_files(
    manifest_path: Path,
    root: Path,
    platform: str,
    expected_identity: dict[str, Any] | None = None,
) -> dict[str, Any]:
    manifest = load_manifest(manifest_path)
    if expected_identity is not None:
        validate_identity(manifest, expected_identity)
    entries = validate_coverage(manifest, platform)
    for entry in entries:
        artifact = root / entry["path"]
        actual = artifact_digest(artifact, entry.get("type"))
        if actual != entry["sha256"]:
            raise ManifestError(
                f"{entry['path']}: sha256 mismatch; expected {entry['sha256']}, got {actual}"
            )
    vocab_hash = next(entry["sha256"] for entry in entries if entry["path"] == "vocab.txt")
    check_tokenizer_hash(manifest.get("tokenizer_hash"), vocab_hash, "vocab.txt")
    return manifest
