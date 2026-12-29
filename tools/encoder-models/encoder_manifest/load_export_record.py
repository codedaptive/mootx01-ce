from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from .export_bar_error import ExportBarError


def load_export_record(path: Path | None) -> dict[str, Any]:
    """Read the pair's export measurement record from path.

    Raises ExportBarError when no path is given or the file is missing,
    unreadable, or not a JSON object: an unmeasured pair cannot meet its bar.
    """
    if path is None:
        raise ExportBarError("no export record: the two-asset pair's accuracy against float32 is unmeasured")
    try:
        value = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        raise ExportBarError(f"cannot read export record {path}: {error}") from error
    if not isinstance(value, dict):
        raise ExportBarError(f"export record root must be an object: {path}")
    return value
