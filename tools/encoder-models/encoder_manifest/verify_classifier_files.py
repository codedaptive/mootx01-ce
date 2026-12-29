from __future__ import annotations

from pathlib import Path
from typing import Any

from .artifact_digest import artifact_digest
from .classifier_coverage import classifier_coverage
from .load_manifest import load_manifest
from .manifest_error import ManifestError
from .validate_identity import validate_identity


def verify_classifier_files(
    manifest_path: Path,
    root: Path,
    platform: str,
    expected_identity: dict[str, Any] | None = None,
) -> dict[str, Any]:
    manifest = load_manifest(manifest_path)
    if expected_identity is not None:
        validate_identity(manifest, expected_identity)
    for entry in classifier_coverage(manifest, platform):
        actual = artifact_digest(root / entry["path"], entry.get("type"))
        if actual != entry["sha256"]:
            raise ManifestError(
                f"{entry['path']}: sha256 mismatch; expected {entry['sha256']}, got {actual}"
            )
    return manifest
