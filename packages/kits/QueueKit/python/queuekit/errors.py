"""QueueKit error vocabulary per QUEUEKIT_SPEC § 6 (error model) and
QUEUEKIT_INTERFACE § 4 — Python.

Its own module so that ``job`` (which raises ``DecodingFailed``) and
``filesystem_backend`` (which imports ``job``) share one hierarchy without an
import cycle.
"""

from __future__ import annotations


class QueueError(Exception):
    pass


class WriteFailed(QueueError):
    pass


class RenameFailed(QueueError):
    pass


class JobNotFound(QueueError):
    pass


class InvalidTerminalStatus(QueueError):
    pass


class InvalidIdentifier(QueueError):
    """A stream_id, job id, or other caller-supplied identifier contains a path
    separator, equals '.' or '..', contains an ASCII control character, or (at
    write) a stream id and job id together longer than
    MAX_CLAIM_IDENTIFIER_UTF8_BYTES UTF-8 bytes, or (at drain lease) a stream id
    longer than MAX_STREAM_ID_UTF8_BYTES UTF-8 bytes.
    """
    pass


class DecodingFailed(QueueError):
    """A job file does not decode (QUEUEKIT_SPEC § 6 Decode, I-6): its
    ``payload`` is not base64url, or its ``extensions`` is missing or not a
    JSON object. Never read as an empty payload or an empty map.
    """
    pass


class CounterExhausted(QueueError):
    """The completion stamp has no representable successor: the last stamp
    is physical 2**63-1 with logical 2**31-1 (R-295). Raised by
    ``FilesystemBackend.complete`` before anything is written for that job.
    Permanent for that backend's clock. Swift ``QueueError.counterExhausted``,
    Rust ``QueueError::CounterExhausted``.
    """
    pass
