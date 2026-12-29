"""Read the ONNX import plan from a manifest's coverage and ext.onnx_export / ext.onnx_source."""

from __future__ import annotations

from typing import Any

from .manifest_error import ManifestError
from .validate_coverage import validate_coverage


def onnx_export_plan(manifest: dict[str, Any]) -> tuple[str, str, str, int]:
    """Return (artifact, shape, weights_file, external_tensors) from the manifest.

    artifact is the manifest's onnx_dir entry path, shape the one entry of
    ext.onnx_export.shapes, weights_file ext.onnx_export.weights_file and
    external_tensors ext.onnx_source.external_tensors. Raises ManifestError
    when any of them is absent or malformed.
    """
    entries = validate_coverage(manifest, "onnx")
    artifact = next(entry["path"] for entry in entries if entry.get("type") == "onnx_dir")
    ext = manifest.get("ext")
    if not isinstance(ext, dict):
        raise ManifestError("manifest ext must record onnx_export and onnx_source")
    source = ext.get("onnx_source")
    if not isinstance(source, dict):
        raise ManifestError("manifest ext.onnx_source must record external_tensors")
    export = ext.get("onnx_export")
    if not isinstance(export, dict):
        raise ManifestError("manifest ext.onnx_export must record shapes and weights_file")
    shapes = export.get("shapes")
    if not isinstance(shapes, list) or len(shapes) != 1 or not isinstance(shapes[0], str):
        raise ManifestError(f"ext.onnx_export.shapes must hold exactly one shape, got {shapes!r}")
    weights_file = export.get("weights_file")
    if not isinstance(weights_file, str) or not weights_file or "/" in weights_file or weights_file in (".", ".."):
        raise ManifestError(f"ext.onnx_export.weights_file must be a bare file name, got {weights_file!r}")
    external = source.get("external_tensors")
    if not isinstance(external, int) or external < 1:
        raise ManifestError(f"ext.onnx_source.external_tensors must be a positive count, got {external!r}")
    return artifact, shapes[0], weights_file, external
