from __future__ import annotations

from typing import Any

from .manifest_error import ManifestError


def validate_identity(manifest: dict[str, Any], expected: dict[str, Any]) -> None:
    for field, value in expected.items():
        if manifest.get(field) != value:
            raise ManifestError(
                f"manifest {field} mismatch; expected {value!r}, got {manifest.get(field)!r}"
            )
