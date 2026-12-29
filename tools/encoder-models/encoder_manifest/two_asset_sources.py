from __future__ import annotations

from pathlib import Path

from .manifest_error import ManifestError


def _half_source(export_prefix: Path, half: str) -> Path:
    flat = export_prefix.parent / f"{export_prefix.name}-{half}.aimodel"
    if flat.is_dir():
        return flat
    source = export_prefix.parent / f"{export_prefix.name}-{half}" / "model.aimodel"
    if not source.is_dir():
        raise ManifestError(f"two-asset export half is missing or not a directory: {source}")
    return source


def two_asset_sources(export_prefix: Path) -> tuple[Path, Path]:
    """Return the (embed, encode) asset folders of a two-asset export.

    Each half is `<prefix>-embed.aimodel` (the flat layout of aimodel's
    handed package) when that directory exists, else
    `<prefix>-embed/model.aimodel` (aimodel's export layout); likewise for
    encode. Raises ManifestError for a missing half, named by its
    export-layout path; embed is looked for first, so a wholly missing
    export names the embed half.
    """
    return _half_source(export_prefix, "embed"), _half_source(export_prefix, "encode")
