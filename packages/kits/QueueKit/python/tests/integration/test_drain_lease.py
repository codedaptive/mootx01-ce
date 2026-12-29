"""Python drain lease tests (FilesystemBackend.acquire_drain_lease, DrainLease)."""

from __future__ import annotations

import os
import re
import threading
import time
import weakref

import pytest

from queuekit import DrainLease, FilesystemBackend, InvalidIdentifier
from queuekit.drain_lease import _beat


def test_acquire_free_stream_writes_owner_and_heartbeat(tmp_path, lease_owner):
    with FilesystemBackend(tmp_path).acquire_drain_lease("encode") as lease:
        assert isinstance(lease, DrainLease)
        assert re.fullmatch(
            rf"pid-{os.getpid()}-[0-9a-f]{{8}}-[0-9a-f]{{4}}-4[0-9a-f]{{3}}-[89ab][0-9a-f]{{3}}-[0-9a-f]{{12}}",
            lease.owner)
        assert lease_owner(tmp_path) == lease.owner
        lease.heartbeat(1234.5)
        assert (tmp_path / "encode.drain.lease").read_bytes() == f"{lease.owner}\n1234.5".encode("utf-8")


def test_beat_updates_heartbeat_and_stops(tmp_path):
    with DrainLease(tmp_path, "encode", f"pid-{os.getpid()}-me") as lease:
        path = tmp_path / "encode.drain.lease"
        lease.heartbeat(time.time() - 3600)
        seeded = float(path.read_bytes().decode("utf-8").split("\n", 1)[1])
        heartbeat = lease.heartbeat
        written = threading.Event()
        stop = threading.Event()

        def heartbeat_and_signal(now):
            heartbeat(now)
            written.set()

        lease.heartbeat = heartbeat_and_signal
        thread = threading.Thread(target=_beat, args=(weakref.ref(lease), stop, 0.01))
        thread.start()
        try:
            assert written.wait(10)
        finally:
            stop.set()
            thread.join(timeout=10)
        assert not thread.is_alive()
        assert float(path.read_bytes().decode("utf-8").split("\n", 1)[1]) > seeded


def test_release_removes_lease_and_temp(tmp_path):
    lease = FilesystemBackend(tmp_path).acquire_drain_lease("encode")
    temp = tmp_path / f".encode.drain.lease.tmp.{lease.owner}"
    temp.write_text("x", encoding="utf-8")
    lease.release()
    assert not (tmp_path / "encode.drain.lease").exists()
    assert not temp.exists()


def test_fresh_lease_of_live_other_owner_refuses(tmp_path, lease_owner):
    backend = FilesystemBackend(tmp_path)
    other = f"pid-{os.getpid()}-other"
    (tmp_path / "encode.drain.lease").write_bytes(f"{other}\n{time.time()}".encode("utf-8"))
    assert backend.acquire_drain_lease("encode") is None
    assert lease_owner(tmp_path) == other


def test_same_owner_reacquires(tmp_path, lease_owner):
    owner = f"pid-{os.getpid()}-me"
    now = time.time()
    with DrainLease(tmp_path, "encode", owner) as first, DrainLease(tmp_path, "encode", owner) as second:
        assert first.try_acquire(now) is True
        assert first.try_acquire(now) is True
        assert second.try_acquire(now) is True
        assert lease_owner(tmp_path) == owner


@pytest.mark.parametrize("holder, age", [
    (f"pid-{os.getpid()}-other", 100.0),
    ("pid-2147483647-x", 0.0),
], ids=["expired-live-holder", "dead-holder-fresh"])
def test_takeover(tmp_path, holder, age, lease_owner):
    backend = FilesystemBackend(tmp_path)
    (tmp_path / "encode.drain.lease").write_bytes(f"{holder}\n{time.time() - age}".encode("utf-8"))
    with backend.acquire_drain_lease("encode") as lease:
        assert lease is not None
        assert lease_owner(tmp_path) == lease.owner
        assert lease.owner != holder


@pytest.mark.parametrize("stream", ["", ".", "..", "a/b", "a\\b", "a\x01b", "a" * 177, "é" * 89])
def test_invalid_stream_refused_before_any_file(tmp_path, stream):
    backend = FilesystemBackend(tmp_path)
    with pytest.raises(InvalidIdentifier):
        backend.acquire_drain_lease(stream)
    assert [n for n in os.listdir(tmp_path) if "drain.lease" in n] == []


@pytest.mark.parametrize("stream, lease_name", [
    ("a" * 176, "a" * 176 + ".drain.lease"),
    ("\u00e9" * 88, "_" * 88 + ".drain.lease"),
], ids=["ascii", "utf8"])
def test_longest_stream_accepted(tmp_path, stream, lease_name):
    with FilesystemBackend(tmp_path).acquire_drain_lease(stream) as lease:
        assert isinstance(lease, DrainLease)
        assert [n for n in os.listdir(tmp_path) if n.endswith(".drain.lease")] == [lease_name]


def test_dead_owner_temp_swept_on_acquire(tmp_path):
    stale = tmp_path / ".encode.drain.lease.tmp.pid-2147483647-x"
    stale.write_text("x", encoding="utf-8")
    with FilesystemBackend(tmp_path).acquire_drain_lease("encode"):
        assert not stale.exists()


@pytest.mark.parametrize("holder, at, expected", [
    (f"pid-{os.getpid()}-other", 1000.0, True),
    (f"pid-{os.getpid()}-other", 985.0, True),
    (f"pid-{os.getpid()}-other", 984.0, False),
    ("pid-2147483647-x", 1000.0, False),
    (f"pid-{os.getpid()}-me", 1000.0, False),
    (None, None, False),
], ids=["fresh-live-other", "ttl-edge-inclusive", "past-ttl", "dead-holder", "own-lease", "no-file"])
def test_is_held_by_other(tmp_path, holder, at, expected):
    path = tmp_path / "encode.drain.lease"
    if holder is not None:
        path.write_bytes(f"{holder}\n{at}".encode("utf-8"))
    with DrainLease(tmp_path, "encode", f"pid-{os.getpid()}-me") as lease:
        assert lease.is_held_by_other(1000.0) is expected
        if holder is None:
            assert not path.exists()
        else:
            assert path.read_text(encoding="utf-8") == f"{holder}\n{at}"
