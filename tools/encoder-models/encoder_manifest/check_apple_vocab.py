from __future__ import annotations

from pathlib import Path

from .check_tokenizer_hash import check_tokenizer_hash
from .constants import SHA256_RE
from .load_manifest import load_manifest
from .manifest_error import ManifestError
from .sha256_file import sha256_file


def check_apple_vocab(manifest: Path, vocab: Path) -> str:
    expected = load_manifest(manifest).get("tokenizer_hash")
    if not isinstance(expected, str) or not SHA256_RE.fullmatch(expected):
        raise ManifestError(f"{manifest}: tokenizer_hash is absent or not 64 lowercase hex characters")
    try:
        actual = sha256_file(vocab)
    except OSError as error:
        raise ManifestError(f"cannot read vocab {vocab}: {error}") from error
    check_tokenizer_hash(expected, actual, str(vocab))
    return actual
