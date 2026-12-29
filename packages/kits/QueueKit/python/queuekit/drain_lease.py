"""DrainLease: one stream's heartbeat-TTL drain lease file, shared with the Swift and Rust drainers."""

from __future__ import annotations

import contextlib
import os
import threading
import time
import weakref
from pathlib import Path

from .holder_is_alive import _holder_is_alive


def _sanitise(text: str) -> str:
    return "".join(c if (c.isascii() and c.isalnum()) or c in "_-" else "_" for c in text)


def _unlink(path: Path) -> None:
    with contextlib.suppress(OSError):
        path.unlink()


def _beat(ref: weakref.ref, stop: threading.Event, interval: float) -> None:
    while not stop.wait(interval) and (lease := ref()) is not None:
        lease.heartbeat(time.time())
        del lease


class DrainLease:
    """A stream-keyed heartbeat-TTL drain lease over `<dir>/<stream>.drain.lease`."""

    TTL_SECS = 15.0
    HEARTBEAT_SECS = 5.0

    def __init__(self, directory: str | os.PathLike, stream: str, owner: str, ttl_secs: float = TTL_SECS):
        safe_stream = _sanitise(stream)
        self._dir = Path(directory)
        self._owner = owner
        self._ttl_secs = ttl_secs
        self._lease_path = self._dir / f"{safe_stream}.drain.lease"
        self._tmp_prefix = f".{safe_stream}.drain.lease.tmp."
        self._tmp_path = self._dir / f"{self._tmp_prefix}{_sanitise(owner)}"
        self._legacy_tmp_prefix = f"{safe_stream}.drain.lease.sb-"
        self._stop = threading.Event()
        self._thread: threading.Thread | None = None

    @property
    def owner(self) -> str:
        """The owner token this lease writes."""
        return self._owner

    def try_acquire(self, now_secs: float) -> bool:
        """Take the lease unless another live owner holds it fresh; True iff it is ours after the call."""
        self._sweep_stale_temps()
        if self._held_by_other(self._read(), now_secs):
            return False
        self._write(now_secs)
        return self._holds()

    def is_held_by_other(self, now_secs: float) -> bool:
        """True iff another live owner holds the lease with a heartbeat within the TTL."""
        return self._held_by_other(self._read(), now_secs)

    def heartbeat(self, now_secs: float) -> None:
        """Rewrite the lease with `now_secs`; does not check ownership."""
        self._write(now_secs)

    def start_heartbeat(self) -> None:
        """Heartbeat every HEARTBEAT_SECS on a daemon thread until release."""
        self._thread = threading.Thread(
            target=_beat, args=(weakref.ref(self), self._stop, self.HEARTBEAT_SECS),
            name="queuekit-drain-lease", daemon=True)
        self._thread.start()

    def release(self) -> None:
        """Stop the heartbeat, remove the lease if ours and remove our temp; idempotent."""
        self._stop.set()
        thread, self._thread = self._thread, None
        if thread is not None and thread is not threading.current_thread():
            thread.join()
        if self._holds():
            _unlink(self._lease_path)
        _unlink(self._tmp_path)

    close = release

    def __enter__(self) -> DrainLease:
        return self

    def __exit__(self, *exc_info: object) -> None:
        self.release()

    def __del__(self) -> None:
        with contextlib.suppress(Exception):
            self.release()

    def _holds(self) -> bool:
        held = self._read()
        return held is not None and held[0] == self._owner

    def _held_by_other(self, held: tuple[str, float] | None, now_secs: float) -> bool:
        return (held is not None and held[0] != self._owner
                and now_secs - held[1] <= self._ttl_secs and _holder_is_alive(held[0]))

    def _sweep_stale_temps(self) -> None:
        try:
            names = os.listdir(self._dir)
        except OSError:
            return
        for name in names:
            rest = name[len(self._tmp_prefix):] if name.startswith(self._tmp_prefix) else self._owner
            if (rest != self._owner and not _holder_is_alive(rest)) or name.startswith(self._legacy_tmp_prefix):
                _unlink(self._dir / name)

    def _read(self) -> tuple[str, float] | None:
        try:
            parts = self._lease_path.read_bytes().decode("utf-8").split("\n", 1)
            return (parts[0], float(parts[1].strip())) if len(parts) == 2 else None
        except (OSError, ValueError):
            return None

    def _write(self, now_secs: float) -> None:
        with contextlib.suppress(OSError):
            self._tmp_path.write_bytes(f"{self._owner}\n{now_secs}".encode("utf-8"))
            try:
                os.replace(self._tmp_path, self._lease_path)
            except OSError:
                _unlink(self._lease_path)
                try:
                    os.replace(self._tmp_path, self._lease_path)
                except OSError:
                    _unlink(self._tmp_path)
