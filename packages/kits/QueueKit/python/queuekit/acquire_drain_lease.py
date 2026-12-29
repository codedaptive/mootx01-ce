"""acquire_drain_lease: take one stream's drain lease under a queue root and start its heartbeat."""

from __future__ import annotations

import os
import time
import uuid

from .drain_lease import DrainLease
from .errors import InvalidIdentifier
from .job import MAX_STREAM_ID_UTF8_BYTES


def acquire_drain_lease(root: str | os.PathLike, stream: str) -> DrainLease | None:
    """Hold `stream`'s drain lease under `root` with a running heartbeat, or None while another live drainer holds it.

    `stream` must already be a valid identifier; raises ``InvalidIdentifier`` when it is longer than
    ``MAX_STREAM_ID_UTF8_BYTES`` UTF-8 bytes.
    """
    stream_len = len(stream.encode("utf-8", "surrogatepass"))
    if stream_len > MAX_STREAM_ID_UTF8_BYTES:
        raise InvalidIdentifier(
            f"longer than {MAX_STREAM_ID_UTF8_BYTES} UTF-8 bytes ({stream_len}): {stream!r}")
    lease = DrainLease(root, stream, f"pid-{os.getpid()}-{uuid.uuid4()}")
    if not lease.try_acquire(time.time()):
        return None
    lease.start_heartbeat()
    return lease
