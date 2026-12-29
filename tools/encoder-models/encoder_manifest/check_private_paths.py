from __future__ import annotations

import re
import tarfile
from pathlib import Path
from typing import BinaryIO, Iterator

from .manifest_error import ManifestError

CHUNK_BYTES = 8 << 20
_SHOWN_BYTES = 120
_OVERLAP_BYTES = 128
_PATTERNS = (
    re.compile(rb"/Users/[A-Za-z0-9._-]+"),
    re.compile(rb"/home/[A-Za-z0-9._-]+/"),
    re.compile(rb"[A-Za-z]:[\\/]+Users[\\/]+[A-Za-z0-9._-]+"),
    re.compile(rb"ai-model-lab"),
    re.compile(rb"llm_models"),
)


def _scan(stream: BinaryIO) -> list[bytes]:
    found: dict[int, bytes] = {}
    tail = b""
    while True:
        chunk = stream.read(CHUNK_BYTES)
        buffer = tail + chunk
        for index, pattern in enumerate(_PATTERNS):
            if index in found:
                continue
            for match in pattern.finditer(buffer):
                cut_at_end = match.end() == len(buffer) and len(match[0]) < _SHOWN_BYTES
                if chunk and cut_at_end:
                    continue
                found[index] = match[0][:_SHOWN_BYTES]
                break
        if not chunk:
            return [found[index] for index in sorted(found)]
        tail = buffer[-_OVERLAP_BYTES:]


def _members(path: Path) -> Iterator[tuple[str, BinaryIO]]:
    if path.is_dir():
        for child in sorted(path.rglob("*")):
            if child.is_file() and not child.is_symlink():
                with child.open("rb") as handle:
                    yield child.relative_to(path).as_posix(), handle
        return
    with tarfile.open(path, "r|*") as archive:
        for member in archive:
            if member.isfile():
                yield member.name, archive.extractfile(member)


def check_private_paths(path: Path) -> list[str]:
    try:
        return [
            f"{name}: {text.decode('utf-8', 'replace')}"
            for name, stream in _members(path)
            for text in _scan(stream)
        ]
    except (OSError, tarfile.TarError) as error:
        raise ManifestError(f"cannot scan {path}: {error}") from error

