"""QueueKit facade per QUEUEKIT_SPEC § 1 (signatures in QUEUEKIT_INTERFACE
§ 3) — Python."""

from __future__ import annotations

import os
from typing import Callable, Iterable

from .claim_gate import QueueClaimGate
from .errors import InvalidTerminalStatus
from .filesystem_backend import FilesystemBackend
from .job import Job, ObservationStatus, ArtifactRef


class QueueKit:
    """Public facade over FilesystemBackend."""

    def __init__(self, root: str | os.PathLike, node_id: int = 1,
                 claim_gate: QueueClaimGate | None = None):
        self.backend = FilesystemBackend(root, node_id=node_id,
                                         claim_gate=claim_gate)

    def send(self, job: Job) -> None:
        self.backend.write(job)

    def drain(self) -> list[tuple[Job, str]]:
        return self.backend.drain_available()

    def watch(self, handler: Callable[[Job, str], None],
              poll_interval: float = 0.2) -> None:
        self.backend.watch(handler, poll_interval=poll_interval)

    def reply(self, job_id: str, status: ObservationStatus,
              artifacts: Iterable[ArtifactRef]) -> None:
        if not status.is_terminal():
            raise InvalidTerminalStatus(status)
        self.backend.complete(job_id, status, artifacts)

    def release(self, job_id: str, session_id: str) -> None:
        self.backend.release(job_id, session_id)

    def in_flight(self) -> list[Job]:
        return self.backend.in_flight()

    def completed(self, stream_id: str | None = None) -> list[Job]:
        return self.backend.completed(stream_id=stream_id)

    def purge_completed(self, stream_id: str, submitted_before_ms: int,
                        limit: int) -> int:
        """Remove up to ``limit`` done jobs of ``stream_id`` submitted before
        ``submitted_before_ms``, oldest first; return the count removed
        (SPEC B-10)."""
        return self.backend.purge_completed(stream_id, submitted_before_ms, limit)
