"""Check an imported ONNX graph's bytes against the digest its manifest pins in ext.onnx_export.graph_sha256."""

from __future__ import annotations

import hashlib
from typing import Any

from .constants import SHA256_RE
from .manifest_error import ManifestError


def verify_imported_graph(manifest: dict[str, Any], name: str, data: bytes) -> str:
    """Return the sha256 of data once it equals ext.onnx_export.graph_sha256[name].

    The importer serializes the graph in memory and calls this before it writes
    anything, so a refused graph leaves no file behind. name is the graph's
    file name, <artifact>-<shape>.onnx, the key the manifest pins it under.
    Raises ManifestError when the entry is absent or not 64 lowercase hex
    characters, or when the digest differs.
    """
    ext = manifest.get("ext")
    export = ext.get("onnx_export") if isinstance(ext, dict) else None
    pinned = export.get("graph_sha256") if isinstance(export, dict) else None
    expected = pinned.get(name) if isinstance(pinned, dict) else None
    if not isinstance(expected, str) or not SHA256_RE.fullmatch(expected):
        raise ManifestError(
            f"ext.onnx_export.graph_sha256[{name!r}] is absent or not 64 lowercase hex characters"
        )
    actual = hashlib.sha256(data).hexdigest()
    if actual != expected:
        raise ManifestError(f"{name}: sha256 mismatch; expected {expected}, got {actual}")
    return actual
