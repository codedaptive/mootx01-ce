from __future__ import annotations

from typing import TYPE_CHECKING

from .job import Job

if TYPE_CHECKING:
    from .filesystem_backend import FilesystemBackend


def claim_if_open(backend: FilesystemBackend) -> list[tuple[Job, str]] | None:
    if backend.claim_gate is not None and not backend.claim_gate.may_claim():
        return None
    return backend._claim_from_new()
