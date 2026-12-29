from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from .manifest_error import ManifestError


def load_manifest(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise ManifestError(f"cannot read manifest {path}: {error}") from error
    if not isinstance(value, dict):
        raise ManifestError(f"manifest root must be an object: {path}")
    return value
