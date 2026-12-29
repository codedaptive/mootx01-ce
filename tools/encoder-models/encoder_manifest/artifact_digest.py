from __future__ import annotations

from pathlib import Path

from .directory_sha256 import directory_sha256
from .manifest_error import ManifestError
from .sha256_file import sha256_file


def artifact_digest(path: Path, file_type: str | None) -> str:
    # aimodel_dir: a Core AI asset (Swift, Apple; one, or each half of a
    # two-asset pair); onnx_dir: the ONNX
    # Runtime asset (Rust, every platform), one graph per shape plus the
    # shared weights file; both digested as a directory.
    if file_type in {"aimodel_dir", "onnx_dir"}:
        return directory_sha256(path)
    if file_type is not None:
        raise ManifestError(f"unsupported manifest file type {file_type!r}")
    if not path.is_file():
        raise ManifestError(f"not a regular file: {path}")
    return sha256_file(path)
