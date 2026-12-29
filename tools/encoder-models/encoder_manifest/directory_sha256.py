from __future__ import annotations

import hashlib
import struct
from pathlib import Path

from .constants import DIRECTORY_HASH_DOMAIN
from .manifest_error import ManifestError


def directory_sha256(directory: Path) -> str:
    """Hash a directory with framed POSIX relative paths, sizes, and bytes.

    v1 framing is:
      domain-tag || repeated(u64be(path-byte-count), path-utf8,
                             u64be(file-byte-count), file-bytes)
    Files are ordered by their POSIX relative path. Symlinks are rejected so
    the digest never depends on a target outside the artifact directory.
    """
    if not directory.is_dir():
        raise ManifestError(f"not a directory: {directory}")
    files: list[tuple[str, Path]] = []
    for child in directory.rglob("*"):
        if child.is_symlink():
            raise ManifestError(f"symlink is not allowed in directory artifact: {child}")
        if child.is_file():
            files.append((child.relative_to(directory).as_posix(), child))
    if not files:
        raise ManifestError(f"directory artifact contains no files: {directory}")
    digest = hashlib.sha256(DIRECTORY_HASH_DOMAIN)
    for relative, child in sorted(files):
        path_bytes = relative.encode("utf-8")
        size = child.stat().st_size
        digest.update(struct.pack(">Q", len(path_bytes)))
        digest.update(path_bytes)
        digest.update(struct.pack(">Q", size))
        with child.open("rb") as handle:
            for chunk in iter(lambda: handle.read(1024 * 1024), b""):
                digest.update(chunk)
    return digest.hexdigest()
