"""Pack a named list of plain files into a byte-reproducible gzip'd USTAR tarball."""

from __future__ import annotations

from pathlib import Path

from .manifest_error import ManifestError
from .pack_onnx_tarball import _write_tarball


def _check_top(top: str | None) -> None:
    if top is not None and (top in ("", ".", "..") or "/" in top or "\\" in top):
        raise ManifestError(f"top folder must be one plain name, got {top!r}")


def _check_sources(sources: list[Path]) -> None:
    if not sources:
        raise ManifestError("no files to pack")
    for source in sources:
        if source.is_symlink() or not source.is_file():
            raise ManifestError(f"{source} must be a regular file")
    names = [source.name for source in sources]
    duplicates = sorted({name for name in names if names.count(name) > 1})
    if duplicates:
        raise ManifestError(f"two files share a member name: {duplicates}")


def pack_file_tarball(sources: list[Path], tarball: Path, top: str | None = None) -> str:
    """Write the regular files sources to tarball; return the tarball's sha256 hex.

    Each source becomes the member <source.name>, or top/<source.name> after a
    0755 directory member top when top is given; file members are ordered by
    name, mode 0644, uid/gid 0, empty owner names and one fixed mtime, packed
    exactly as pack_onnx_tarball packs. Raises ManifestError, before tarball is
    created, when tarball exists, sources is empty, a source is a symlink or not
    a regular file, two sources share a name, or top is not one plain name.
    """
    if tarball.exists() or tarball.is_symlink():
        raise ManifestError(f"tarball already exists: {tarball}")
    _check_top(top)
    _check_sources(sources)
    prefix = "" if top is None else f"{top}/"
    files = sorted((f"{prefix}{source.name}", source) for source in sources)
    head: list[tuple[str, Path | None]] = [] if top is None else [(top, None)]
    return _write_tarball(tarball, [*head, *files])
