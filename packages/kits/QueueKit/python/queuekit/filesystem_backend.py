"""FilesystemBackend Python implementation. Job and signal bytes follow
QUEUEKIT_SPEC C-7. The drain does not meet I-3 or B-2: it claims with a direct
new/ to cur/ rename and has no limit, no reclaim and no stream-scoped drain.
That is the known Python divergence recorded in QUEUEKIT_SPEC § 7.

POSIX maildir. Jobs move by atomic no-replace rename; the drain lease
(acquire_drain_lease) by rename-replace.
Zero required external dependencies (stdlib only). `watch()` uses a
polling loop; `watchdog` is optional and not required.
"""

from __future__ import annotations

import ctypes
import errno
import logging
import os
import sys
import time
from pathlib import Path
from typing import Callable, Iterable

from .acquire_drain_lease import acquire_drain_lease as _acquire_drain_lease
from .advance_hlc import advance_hlc
from .claim_gate import QueueClaimGate
from .claim_gate_retry_interval import CLAIM_GATE_RETRY_INTERVAL
from .claim_if_open import claim_if_open
from .drain_lease import DrainLease
from .find_claimed_file import find_claimed_file
from .frontier_entries import frontier_entries
from .release_claimed_job import release_claimed_job
from .job import (
    Job,
    SignalFile,
    ObservationStatus,
    ArtifactRef,
    HLC,
    encode_job,
    decode_job,
    encode_signal,
    filename_for_job,
    new_session_id,
    MAX_CLAIM_IDENTIFIER_UTF8_BYTES,
)
from .errors import (
    InvalidIdentifier,
    InvalidTerminalStatus,
    JobNotFound,
    QueueError,
    RenameFailed,
    WriteFailed,
)


STALE_TMP_SECONDS = 5 * 60

_log = logging.getLogger("queuekit")


def _rename_no_replace(src: str | os.PathLike, dst: str | os.PathLike) -> None:
    """Atomically rename ``src`` to ``dst`` only if ``dst`` is absent.

    Use native no-replace rename, not link+unlink: two drainers could both
    link the same source and both win. Filesystem EINVAL/ENOTSUP fails
    closed, with no fallback to os.rename/os.replace. Unsupported platforms
    or missing libc symbols raise ENOTSUP without moving either path.
    """
    src_bytes, dst_bytes = os.fsencode(src), os.fsencode(dst)
    # c_char_p truncates at NUL; reject before libc can rename a path prefix.
    if b"\x00" in src_bytes or b"\x00" in dst_bytes:
        raise ValueError("embedded null byte")
    if sys.platform not in ("darwin", "linux"):
        raise OSError(errno.ENOTSUP, os.strerror(errno.ENOTSUP),
                      src, None, dst)
    libc = ctypes.CDLL(None, use_errno=True)
    try:
        if sys.platform == "darwin":
            rename = libc.renamex_np
            rename.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
            rename.restype = ctypes.c_int
            result = rename(src_bytes, dst_bytes, 0x4)  # RENAME_EXCL
        else:
            rename = libc.renameat2
            rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int,
                               ctypes.c_char_p, ctypes.c_uint]
            rename.restype = ctypes.c_int
            # AT_FDCWD = -100; RENAME_NOREPLACE = 1 (glibc 2.28+).
            result = rename(-100, src_bytes, -100, dst_bytes, 1)
    except AttributeError as e:
        raise OSError(errno.ENOTSUP, os.strerror(errno.ENOTSUP),
                      src, None, dst) from e
    if result != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), src, None, dst)


def _escaped_name(name: str) -> str:
    """A file name as the refusal line writes it: each character in
    ``A-Z a-z 0-9 . _ -`` as itself, any other as ``\\u{hex}``, so a name
    holding a newline or forged text cannot write a second line."""
    return "".join(
        c if c.isascii() and (c.isalnum() or c in "._-") else f"\\u{{{ord(c):x}}}"
        for c in name)


def _log_retired_refused_job(name: str) -> None:
    """One line, error level, naming the refused job file a drain retired to
    done/ and never its content (QUEUEKIT_SPEC B-6)."""
    _log.error("retired refused job file to done/: %s", _escaped_name(name))


def _log_refused_job_not_retired(name: str, err: int | None) -> None:
    """One escaped error line naming the refused file and its retirement failure
    (QUEUEKIT_SPEC B-6); the drain silences ENOENT only when the source is gone."""
    if err == errno.EEXIST:
        _log.error("refused job file not retired: done/ already holds %s", _escaped_name(name))
    else:
        reason = "no errno" if err is None else f"errno {err}"
        _log.error("refused job file not retired: move to done/ failed (%s) for %s",
                   reason, _escaped_name(name))


class FilesystemBackend:
    """POSIX maildir backend. Its drain is the known divergence from SPEC I-3
    and B-2 recorded in QUEUEKIT_SPEC § 7: no claim/ two-step claim, no limit,
    no reclaim of orphaned claims, no stream-scoped drain, and no pending or
    in-flight counts. Do not read the drain as SPEC-compliant."""

    def __init__(self, root: str | os.PathLike, node_id: int = 1,
                 claim_gate: QueueClaimGate | None = None):
        self.root = Path(root)
        self.node_id = node_id
        self.claim_gate = claim_gate
        self._hlc_last_physical: int = 0
        self._hlc_last_logical: int = 0
        self._ensure_maildir()
        self._clean_stale_tmp()

    # --- maildir management ---

    @property
    def tmp_dir(self) -> Path: return self.root / "tmp"

    @property
    def new_dir(self) -> Path: return self.root / "new"

    @property
    def cur_dir(self) -> Path: return self.root / "cur"

    @property
    def done_dir(self) -> Path: return self.root / "done"

    def _ensure_maildir(self) -> None:
        for d in (self.tmp_dir, self.new_dir, self.cur_dir, self.done_dir):
            d.mkdir(parents=True, exist_ok=True)

    def _clean_stale_tmp(self) -> None:
        if not self.tmp_dir.exists():
            return
        # SPEC I-8: sanctioned infrastructure clock read (tmp/ stale sweep).
        cutoff = time.time() - STALE_TMP_SECONDS
        for entry in self.tmp_dir.iterdir():
            try:
                if entry.stat().st_mtime < cutoff:
                    entry.unlink()
            except OSError:
                pass

    # --- Identifier validation ---

    @staticmethod
    def _validate_identifier(id: str) -> None:
        """Validate that ``id`` is a safe single filesystem path component.

        An identifier used to build a queue path (stream_id, job id, or any
        caller-influenced component) must not contain characters that could
        escape the queue root via path traversal. Specifically, rejects:

        - empty strings
        - "." or ".." (dot directory components)
        - "/" or "\\" (POSIX and Windows path separators)
        - ASCII control characters 0x00–0x1F and 0x7F

        Legitimate identifiers — 32-char hex job ids, stream names like
        "encode" or "dreaming" — all pass. Raises ``InvalidIdentifier``
        on rejection. Carries no length bound: ``complete`` runs it alone, so
        a job already in the queue is never refused by its id's length.
        """
        if not id:
            raise InvalidIdentifier("empty identifier")
        if id in (".", ".."):
            raise InvalidIdentifier(f"dot component: {id!r}")
        for ch in id:
            if ch in ("/", "\\"):
                raise InvalidIdentifier(f"path separator in {id!r}")
            v = ord(ch)
            if v <= 0x1F or v == 0x7F:
                raise InvalidIdentifier(f"control character in {id!r}")

    @classmethod
    def _validate_job_identifiers(cls, stream_id: str, job_id: str) -> None:
        """A job's stream id and job id as ``write`` checks them (SPEC § 6):
        each a safe path component, the two together at most
        ``MAX_CLAIM_IDENTIFIER_UTF8_BYTES`` UTF-8 bytes.
        """
        cls._validate_identifier(stream_id)
        cls._validate_identifier(job_id)
        # surrogatepass: count a lone surrogate instead of raising here.
        stream_len = len(stream_id.encode("utf-8", "surrogatepass"))
        job_len = len(job_id.encode("utf-8", "surrogatepass"))
        if stream_len + job_len > MAX_CLAIM_IDENTIFIER_UTF8_BYTES:
            raise InvalidIdentifier(
                f"stream id ({stream_len} UTF-8 bytes) plus job id ({job_len}) "
                f"longer than {MAX_CLAIM_IDENTIFIER_UTF8_BYTES} UTF-8 bytes, "
                f"stream {stream_id!r}: {job_id!r}")

    def acquire_drain_lease(self, stream: str) -> DrainLease | None:
        """Hold `stream`'s drain lease with a running heartbeat, or None while another live drainer holds it."""
        self._validate_identifier(stream)
        return _acquire_drain_lease(self.root, stream)

    # --- HLC ---

    def _next_hlc(self) -> HLC:
        # SPEC I-8: sanctioned infrastructure clock read (HLC physical time at completion).
        now_ms = int(time.time() * 1000)
        # State moves only once advance_hlc returned: a refusal leaves it as is.
        stamp = advance_hlc(self._hlc_last_physical, self._hlc_last_logical,
                            self.node_id, now_ms)
        self._hlc_last_physical = stamp.physical_time
        self._hlc_last_logical = stamp.logical_count
        return stamp

    # --- write (SPEC B-1) ---

    def write(self, job: Job) -> None:
        # Validate before any filesystem path construction (SPEC § 6).
        self._validate_job_identifiers(job.stream_id, job.id)
        encoded = encode_job(job)
        filename = filename_for_job(job)
        tmp_path = self.tmp_dir / filename
        new_path = self.new_dir / filename

        # Step 3: O_CREAT | O_EXCL, mode 0o600 (owner read/write only). Job
        # files carry encoded payloads (estate paths, content) and must not be
        # group- or world-readable.
        try:
            fd = os.open(str(tmp_path),
                         os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        except OSError as e:
            raise WriteFailed(f"open O_EXCL failed: {e}") from e
        try:
            # Step 4 + 5: write + fsync (before close)
            written = 0
            while written < len(encoded):
                w = os.write(fd, encoded[written:])
                if w <= 0:
                    raise WriteFailed("short write")
                written += w
            os.fsync(fd)
        finally:
            os.close(fd)  # Step 6

        # Step 7: rename tmp -> new
        try:
            _rename_no_replace(str(tmp_path), str(new_path))
        except FileNotFoundError:
            # ENOENT — recreate new/ and retry the rename once (SPEC B-1).
            self.new_dir.mkdir(parents=True, exist_ok=True)
            try:
                _rename_no_replace(str(tmp_path), str(new_path))
            except OSError as e:
                try: os.unlink(str(tmp_path))
                except OSError: pass
                if e.errno in (errno.EEXIST, errno.EINVAL, errno.ENOTSUP):
                    raise RenameFailed(f"{tmp_path} -> {new_path}: {e}") from e
                raise WriteFailed(f"rename retry failed: {e}") from e
        except OSError as e:
            try: os.unlink(str(tmp_path))
            except OSError: pass
            if e.errno == errno.EXDEV:
                raise WriteFailed(
                    f"tmp and new on different filesystems: {e}") from e
            raise RenameFailed(f"{tmp_path} -> {new_path}: {e}") from e

        # Step 8: fsync the new/ directory
        try:
            dfd = os.open(str(self.new_dir), os.O_RDONLY)
            try: os.fsync(dfd)
            finally: os.close(dfd)
        except OSError:
            pass

    def drain_available(self) -> list[tuple[Job, str]]:
        claimed = claim_if_open(self)
        return [] if claimed is None else claimed

    def _claim_from_new(self) -> list[tuple[Job, str]]:
        try:
            entries = sorted(os.listdir(self.new_dir))
        except OSError as e:
            raise QueueError(f"cannot list new/: {e}") from e

        claimed_files: list[str] = []
        for entry in entries:
            src = self.new_dir / entry
            dst = self.cur_dir / entry
            try:
                _rename_no_replace(str(src), str(dst))
                claimed_files.append(entry)
            except FileNotFoundError:
                continue
            except OSError as e:
                if e.errno == errno.EEXIST and not src.exists():
                    continue
                raise RenameFailed(f"{src} -> {dst}: {e}") from e

        results: list[tuple[Job, str]] = []
        for entry in claimed_files:
            path = self.cur_dir / entry
            try:
                data = path.read_bytes()
            except OSError:
                continue
            try:
                job = decode_job(data)
                results.append((job, new_session_id()))
            except Exception:
                try:
                    _rename_no_replace(str(path), str(self.done_dir / entry))
                except OSError as e:
                    if e.errno == errno.ENOENT:
                        try:
                            os.lstat(path)
                        except FileNotFoundError:
                            continue
                        except OSError:
                            pass
                    _log_refused_job_not_retired(entry, e.errno)
                    continue
                _log_retired_refused_job(entry)

        results.sort(key=lambda p: (
            p[0].submitted_at.physical_time,
            p[0].submitted_at.logical_count,
            p[0].submitted_at.node_id,
        ))
        return results

    def watch(self, handler: Callable[[Job, str], None],
              poll_interval: float = 0.2) -> None:
        last_snapshot: set[str] = set()
        try:
            last_snapshot = set(os.listdir(self.new_dir))
        except OSError:
            pass
        claimed = claim_if_open(self)
        while True:
            for job, session in claimed or []:
                handler(job, session)
            time.sleep(CLAIM_GATE_RETRY_INTERVAL if claimed is None else poll_interval)
            try:
                current: set[str] | None = set(os.listdir(self.new_dir))
            except OSError:
                current = None
            changed = current is not None and current != last_snapshot
            if changed:
                last_snapshot = current
            claimed = claim_if_open(self) if changed or claimed is None else []

    def complete(self, job_id: str, status: ObservationStatus,
                 artifacts: Iterable[ArtifactRef]) -> None:
        self._validate_identifier(job_id)
        if not status.is_terminal():
            raise InvalidTerminalStatus(status)
        artifacts = list(artifacts)

        match = find_claimed_file(self.cur_dir, job_id)
        if match is None:
            raise JobNotFound(job_id)

        completed = self._next_hlc()
        signal = SignalFile(
            job_id=job_id, status=status,
            artifacts=artifacts, completed_at=completed)
        signal_data = encode_signal(signal)
        signal_tmp = self.tmp_dir / f"{job_id}.signal"
        signal_final = self.done_dir / f"{job_id}.signal"
        fd = os.open(str(signal_tmp),
                     os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        try:
            os.write(fd, signal_data)
            os.fsync(fd)
        finally:
            os.close(fd)
        try:
            _rename_no_replace(str(signal_tmp), str(signal_final))
        except OSError as e:
            try: os.unlink(str(signal_tmp))
            except OSError: pass
            raise RenameFailed(f"{signal_tmp} -> {signal_final}: {e}") from e

        try:
            _rename_no_replace(str(self.cur_dir / match),
                               str(self.done_dir / match))
        except OSError as e:
            try: os.unlink(str(signal_final))
            except OSError: pass
            raise RenameFailed(f"complete rename: {e}") from e

    def release(self, job_id: str, session_id: str) -> None:
        release_claimed_job(self, job_id, _rename_no_replace)

    # --- inFlight / completed ---

    def in_flight(self) -> list[Job]:
        return self._list_jobs(self.cur_dir, stream_id=None, probe="in_flight")

    def completed(self, stream_id: str | None = None) -> list[Job]:
        return self._list_jobs(self.done_dir, stream_id=stream_id, probe="completed")

    # --- purge_completed (SPEC B-10) ---

    def purge_completed(self, stream_id: str, submitted_before_ms: int,
                        limit: int) -> int:
        """Remove up to ``limit`` done jobs of ``stream_id`` whose submit HLC
        physical time is before ``submitted_before_ms``, oldest submit first,
        each with its signal; return the count removed (SPEC B-10).

        A ``limit`` of zero or less removes nothing. Jobs in new/ or cur/ and
        other streams' jobs are never touched, and the cutoff is compared with
        the submit HLC alone, never a clock or a file's mtime. A job file
        another purger removed first is not counted.
        """
        if limit <= 0:
            return 0
        candidates = self._purge_candidates(stream_id, submitted_before_ms)
        removed = 0
        try:
            for name, job in candidates[:limit]:
                # The job file goes first and counts once it is gone: a crash
                # before the signal unlink leaves a signal with no job file,
                # which job listings skip, where the other order would leave a
                # done job without its signal that no purge could remove.
                if not self._unlink_in_done(name):
                    continue
                removed += 1
                self._unlink_in_done(f"{job.id}.signal")
        finally:
            if removed:
                # Best-effort, as write() syncs new/, and also when a later
                # unlink raises: the job files already unlinked are gone.
                try:
                    dfd = os.open(str(self.done_dir), os.O_RDONLY)
                    try: os.fsync(dfd)
                    finally: os.close(dfd)
                except OSError:
                    pass
        return removed

    def _purge_candidates(self, stream_id: str,
                          submitted_before_ms: int) -> list[tuple[str, Job]]:
        """The done/ job files ``purge_completed`` may remove, as (file name,
        job) pairs in submit HLC order, then file name.

        Only done/ job files are listed, so a signal whose job is still in cur/
        stays. A file that does not read or decode stays, and so does one with
        no done/<job_id>.signal: without its signal it is not a done job.
        """
        candidates: list[tuple[str, Job]] = []
        for entry in sorted(frontier_entries(self.done_dir, "purge_completed")):
            if entry.endswith(".signal"):
                continue
            try:
                job = decode_job((self.done_dir / entry).read_bytes())
                # The id comes from file content and builds the signal path.
                self._validate_identifier(job.id)
            except Exception:
                continue
            if (job.stream_id == stream_id
                    and job.submitted_at.physical_time < submitted_before_ms
                    and os.path.isfile(self.done_dir / f"{job.id}.signal")):
                candidates.append((entry, job))
        candidates.sort(key=lambda c: (
            c[1].submitted_at.physical_time,
            c[1].submitted_at.logical_count,
            c[1].submitted_at.node_id,
            c[0],
        ))
        return candidates

    def _unlink_in_done(self, name: str) -> bool:
        """Unlink done/``name``; False when it is already gone, as when a
        concurrent purger removed it. Any other failure raises ``WriteFailed``."""
        try:
            os.unlink(self.done_dir / name)
        except FileNotFoundError:
            return False
        except OSError as e:
            raise WriteFailed(f"cannot remove done/{name}: {e}") from e
        return True

    def _list_jobs(self, dir: Path, stream_id: str | None, probe: str) -> list[Job]:
        jobs: list[Job] = []
        for entry in sorted(frontier_entries(dir, probe)):
            if entry.endswith(".signal"):
                continue
            path = dir / entry
            try:
                data = path.read_bytes()
                job = decode_job(data)
            except Exception:
                continue
            if stream_id is not None and job.stream_id != stream_id:
                continue
            jobs.append(job)
        return jobs
