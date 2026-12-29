from __future__ import annotations

from pathlib import Path
from typing import Any

from .load_export_record import load_export_record
from .load_manifest import load_manifest
from .two_asset_manifest import two_asset_manifest
from .write_manifest import write_manifest


def record_two_asset(manifest_path: Path, entries: list[dict[str, Any]], export_record: Path) -> dict[str, Any]:
    """Record a packed two-asset pair and its export measurement in a manifest.

    Loads the manifest and export_record, builds the result with
    two_asset_manifest, and writes it. Everything is checked before the file
    is written, so a refusal leaves it unchanged: ManifestError for an
    unreadable manifest or what two_asset_manifest refuses, ExportBarError
    for a missing or unreadable record or one that misses its bar or is not
    for these embed and encode digests. Returns the written manifest.
    """
    manifest = two_asset_manifest(load_manifest(manifest_path), entries, load_export_record(export_record))
    write_manifest(manifest_path, manifest)
    return manifest
