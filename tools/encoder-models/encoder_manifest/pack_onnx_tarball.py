"""Pack vocab.txt and one onnx_dir into a byte-reproducible gzip'd USTAR tarball."""

from __future__ import annotations

import gzip
import tarfile
from pathlib import Path
from typing import Iterable

from .manifest_error import ManifestError
from .sha256_file import sha256_file

_MTIME = 946684800


def _members(root: Path, artifact: str) -> list[tuple[str, Path]]:
    """List (member name, source path) in pack order, refusing any tree but vocab.txt plus artifact/."""
    entries = {child.name: child for child in root.iterdir()}
    if set(entries) != {"vocab.txt", artifact}:
        raise ManifestError(f"{root} must hold exactly vocab.txt and {artifact}, got {sorted(entries)}")
    vocab, directory = entries["vocab.txt"], entries[artifact]
    if vocab.is_symlink() or not vocab.is_file():
        raise ManifestError(f"{vocab} must be a regular file")
    if directory.is_symlink() or not directory.is_dir():
        raise ManifestError(f"{directory} must be a directory")
    inside: list[tuple[str, Path]] = []
    for child in directory.rglob("*"):
        if child.is_symlink():
            raise ManifestError(f"symlink is not allowed in an onnx tarball: {child}")
        inside.append((f"{artifact}/{child.relative_to(directory).as_posix()}", child))
    return [("vocab.txt", vocab), (artifact, directory), *sorted(inside)]


def _tarinfo(name: str, path: Path | None) -> tarfile.TarInfo:
    info = tarfile.TarInfo(name)
    info.mtime = _MTIME
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    if path is None or path.is_dir():
        info.type, info.mode = tarfile.DIRTYPE, 0o755
    else:
        info.mode, info.size = 0o644, path.stat().st_size
    return info


def _write_tarball(tarball: Path, members: Iterable[tuple[str, Path | None]]) -> str:
    """Write members in order to a new reproducible gzip'd USTAR tarball; return its sha256 hex.

    A member whose path is None or a directory is a 0755 directory entry; any
    other is a 0644 file with that path's bytes.
    """
    with tarball.open("xb") as raw, gzip.GzipFile(
        filename="", mode="wb", compresslevel=9, fileobj=raw, mtime=0
    ) as compressed, tarfile.open(fileobj=compressed, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for name, path in members:
            info = _tarinfo(name, path)
            if path is None or info.isdir():
                tar.addfile(info)
                continue
            with path.open("rb") as handle:
                tar.addfile(info, handle)
    return sha256_file(tarball)


def pack_onnx_tarball(root: Path, artifact: str, tarball: Path) -> str:
    """Write root's vocab.txt and artifact/ to tarball; return the tarball's sha256 hex.

    Members are vocab.txt, artifact/, then every file and directory under
    artifact by sorted POSIX relative path; uid/gid 0, empty owner names, mode
    0644 for files and 0755 for directories, one fixed mtime. The gzip layer
    has header mtime 0, no file name and compresslevel 9. Raises ManifestError
    when tarball exists, or root holds anything but vocab.txt and the artifact
    directory, or a symlink; the tree is checked before tarball is created.
    """
    if tarball.exists() or tarball.is_symlink():
        raise ManifestError(f"tarball already exists: {tarball}")
    return _write_tarball(tarball, _members(root, artifact))
