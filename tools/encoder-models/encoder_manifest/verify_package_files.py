from __future__ import annotations

from pathlib import Path
from typing import Any

from .artifact_digest import artifact_digest
from .load_manifest import load_manifest
from .manifest_error import ManifestError
from .validate_coverage import _file_entries
from .validate_identity import validate_identity


def verify_package_files(
    manifest_path: Path,
    root: Path,
    expected_identity: dict[str, Any] | None = None,
) -> dict[str, Any]:
    manifest = load_manifest(manifest_path)
    if expected_identity is not None:
        validate_identity(manifest, expected_identity)
    entries = _file_entries(manifest)
    expected = {Path(entry["path"]).parts[0] for entry in entries}
    try:
        present = {child.name for child in root.iterdir()}
    except OSError as error:
        raise ManifestError(f"cannot list package root {root}: {error}") from error
    if present != expected:
        raise ManifestError(
            f"package root {root} must hold exactly {sorted(expected)}; "
            f"missing {sorted(expected - present)}, extra {sorted(present - expected)}"
        )
    for entry in entries:
        actual = artifact_digest(root / entry["path"], entry.get("type"))
        if actual != entry["sha256"]:
            raise ManifestError(f"{entry['path']}: sha256 mismatch; expected {entry['sha256']}, got {actual}")
    return manifest
