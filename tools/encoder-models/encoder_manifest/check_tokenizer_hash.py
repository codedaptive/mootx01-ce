from __future__ import annotations

from .manifest_error import ManifestError


def check_tokenizer_hash(tokenizer_hash: object, vocab_sha256: str | None, vocab: str) -> None:
    if tokenizer_hash != vocab_sha256:
        raise ManifestError(f"{vocab}: sha256 {vocab_sha256} does not equal tokenizer_hash {tokenizer_hash!r}")
