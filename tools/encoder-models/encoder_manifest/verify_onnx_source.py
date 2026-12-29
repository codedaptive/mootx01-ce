"""Check a pinned ONNX source artifact's graph and weights against the manifest's ext.onnx_source."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from .constants import SHA256_RE
from .manifest_error import ManifestError
from .sha256_file import sha256_file


def _source_file(source: dict[str, Any], role: str, source_dir: Path) -> Path:
    entry = source.get(role)
    if not isinstance(entry, dict):
        raise ManifestError(f"ext.onnx_source.{role} must be an object with path and sha256")
    name, expected = entry.get("path"), entry.get("sha256")
    if not isinstance(name, str) or name in ("", ".", "..") or "/" in name or "\\" in name:
        raise ManifestError(f"ext.onnx_source.{role}.path must be a bare file name, got {name!r}")
    if not isinstance(expected, str) or not SHA256_RE.fullmatch(expected):
        raise ManifestError(f"ext.onnx_source.{role}.sha256 is absent or not 64 lowercase hex characters")
    path = source_dir / name
    if not path.is_file():
        raise ManifestError(f"{name}: onnx source file is missing from {source_dir}")
    actual = sha256_file(path)
    if actual != expected:
        raise ManifestError(f"{name}: sha256 mismatch; expected {expected}, got {actual}")
    return path


def verify_onnx_source(manifest: dict[str, Any], source_dir: Path) -> tuple[Path, Path]:
    """Return (graph, weights) under source_dir once both match ext.onnx_source's sha256.

    Raises ManifestError when ext.onnx_source is absent or malformed, a path is
    not a bare file name, a file is missing, or a digest differs.
    """
    ext = manifest.get("ext")
    source = ext.get("onnx_source") if isinstance(ext, dict) else None
    if not isinstance(source, dict):
        raise ManifestError("manifest ext.onnx_source must record the pinned graph and weights")
    return _source_file(source, "graph", source_dir), _source_file(source, "weights", source_dir)
