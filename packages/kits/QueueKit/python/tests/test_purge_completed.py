"""Purge of completed jobs (QUEUEKIT_SPEC B-10; R-321, S-301), FilesystemBackend.

``purge_completed(stream_id, submitted_before_ms, limit)`` removes up to
``limit`` done jobs of one stream whose submit HLC physical time is before the
cutoff, oldest submit first, and returns the count removed. A done job is a
done/ file that decodes as a Job and has its done/<job_id>.signal; the purge
removes both. The vectors match the Swift and Rust twins.
"""

from __future__ import annotations

import os
from pathlib import Path

import pytest

from queuekit import filesystem_backend
from queuekit.errors import QueueError, WriteFailed
from queuekit import (
    HLC,
    FilesystemBackend,
    Job,
    ObservationStatus,
    QueueKit,
    SignalFile,
    encode_job,
    encode_signal,
    filename_for_job,
)

P = 1_700_000_000_000
CUTOFF = P + 5


def make_job(job_id: str, stream_id: str, phys: int,
             logical: int = 0, node: int = 1) -> Job:
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=HLC(physical_time=phys, logical_count=logical, node_id=node),
        priority=50,
        payload=b"",
        extensions={},
    )


def finish(backend: FilesystemBackend, *jobs: Job) -> None:
    """Write, claim and complete each job as DONE, leaving it in done/."""
    for job in jobs:
        backend.write(job)
    backend.drain_available()
    for job in jobs:
        backend.complete(job.id, ObservationStatus.DONE, [])


def five_done_on_s(backend: FilesystemBackend) -> list[Job]:
    jobs = [make_job("a", "s", P + 1), make_job("b", "s", P + 2),
            make_job("c", "s", P + 3), make_job("d", "s", P + 5),
            make_job("g", "s", P + 9)]
    finish(backend, *jobs)
    return jobs


def completed_ids(backend: FilesystemBackend, stream_id: str) -> list[str]:
    return [job.id for job in backend.completed(stream_id)]


def test_filesystem_purge_removes_the_oldest_done_jobs_before_the_cutoff(tmp_path: Path):
    """Only done jobs submitted strictly before the cutoff go, each with its
    signal; a job submitted at the cutoff stays (B-10)."""
    backend = FilesystemBackend(tmp_path)
    jobs = five_done_on_s(backend)

    assert backend.purge_completed("s", CUTOFF, 10) == 3

    assert completed_ids(backend, "s") == ["d", "g"]
    done = tmp_path / "done"
    for job in jobs[:3]:
        assert not (done / filename_for_job(job)).exists()
        assert not (done / f"{job.id}.signal").exists()
    for job in jobs[3:]:
        assert (done / filename_for_job(job)).exists()
        assert (done / f"{job.id}.signal").exists()


def test_filesystem_purge_is_bounded_and_idempotent(tmp_path: Path):
    """The limit caps each call, oldest submit first; a limit of zero removes
    nothing; once nothing is left before the cutoff a purge returns 0 (B-10)."""
    backend = FilesystemBackend(tmp_path)
    five_done_on_s(backend)

    assert backend.purge_completed("s", CUTOFF, 2) == 2
    assert completed_ids(backend, "s") == ["c", "d", "g"]
    assert backend.purge_completed("s", CUTOFF, 0) == 0
    assert completed_ids(backend, "s") == ["c", "d", "g"]
    assert backend.purge_completed("s", CUTOFF, 2) == 1
    assert backend.purge_completed("s", CUTOFF, 2) == 0
    assert completed_ids(backend, "s") == ["d", "g"]


def test_filesystem_purge_spares_new_cur_and_other_streams(tmp_path: Path):
    """Jobs in new/ or cur/, and done jobs of another stream, are never
    purged, even when submitted before the cutoff (B-10)."""
    backend = FilesystemBackend(tmp_path)
    finish(backend, make_job("a", "s", P + 1), make_job("x", "t", P + 1))
    # The Python drain has no stream scope and no limit (SPEC § 7), so f is
    # written and claimed alone before e is written and left in new/.
    f = make_job("f", "s", P + 0)
    backend.write(f)
    backend.drain_available()
    e = make_job("e", "s", P + 0)
    backend.write(e)

    assert backend.purge_completed("s", CUTOFF, 10) == 1

    assert completed_ids(backend, "s") == []
    assert completed_ids(backend, "t") == ["x"]
    assert (tmp_path / "new" / filename_for_job(e)).exists()
    assert [job.id for job in backend.in_flight()] == ["f"]


def test_filesystem_purge_spares_unsignalled_and_refused_files_and_orphan_signals(tmp_path: Path):
    """A done/ file without its signal (refused or hand-planted) stays, and a
    signal whose job is still in cur/ stays; only a signalled done job goes
    (B-10)."""
    backend = FilesystemBackend(tmp_path)
    finish(backend, make_job("a", "s", P + 1))
    done = tmp_path / "done"
    garbage = done / "garbage-not-a-job"
    garbage.write_bytes(b"\x00not json")
    u = make_job("u", "s", P + 1)
    unsignalled = done / filename_for_job(u)
    unsignalled.write_bytes(encode_job(u))
    o = make_job("o", "s", P + 1)
    backend.write(o)
    backend.drain_available()
    orphan_signal = done / "o.signal"
    orphan_signal.write_bytes(encode_signal(SignalFile(
        job_id="o", status=ObservationStatus.DONE, artifacts=[],
        completed_at=HLC(physical_time=P + 1, logical_count=0, node_id=1))))

    assert backend.purge_completed("s", CUTOFF, 10) == 1

    assert garbage.exists()
    assert unsignalled.exists()
    assert orphan_signal.exists()
    assert (tmp_path / "cur" / filename_for_job(o)).exists()


def test_facade_purge_completed_runs_the_backend_purge(tmp_path: Path):
    """The QueueKit facade's purge_completed purges through its backend (B-10)."""
    kit = QueueKit(tmp_path)
    finish(kit.backend, make_job("a", "s", P + 1), make_job("b", "s", P + 2))

    assert kit.purge_completed("s", CUTOFF, 10) == 2

    assert kit.completed("s") == []


def test_filesystem_purge_orders_tied_submit_times_by_logical_count_then_node(tmp_path: Path):
    """Done jobs with the same submit physical time go in logical count order,
    then node id order: the full submit HLC order (B-10)."""
    backend = FilesystemBackend(tmp_path)
    finish(backend,
           make_job("h1", "s", P + 1, logical=1, node=1),
           make_job("h2", "s", P + 1, logical=0, node=2),
           make_job("h3", "s", P + 1, logical=0, node=1))

    assert backend.purge_completed("s", CUTOFF, 1) == 1
    assert completed_ids(backend, "s") == ["h2", "h1"]
    assert backend.purge_completed("s", CUTOFF, 1) == 1
    assert completed_ids(backend, "s") == ["h1"]
    assert backend.purge_completed("s", CUTOFF, 1) == 1
    assert completed_ids(backend, "s") == []
    assert backend.purge_completed("s", CUTOFF, 1) == 0


root_ignores_modes = pytest.mark.skipif(
    os.geteuid() == 0, reason="root ignores the directory mode bits")


def on_unlink(monkeypatch: pytest.MonkeyPatch, target: Path, action) -> list:
    """Run ``action(real_unlink)`` the first time the backend unlinks
    ``target``, then the real unlink; the returned list records that it ran."""
    real_unlink = os.unlink
    fired: list = []

    def wrapper(path, *args, **kwargs):
        if Path(path) == target and not fired:
            fired.append(path)
            action(real_unlink)
        return real_unlink(path, *args, **kwargs)

    monkeypatch.setattr(filesystem_backend.os, "unlink", wrapper)
    return fired


def record_syncs(monkeypatch: pytest.MonkeyPatch) -> list[int]:
    """Record the inode of every directory or file the backend fsyncs from
    now on; patch after setup so the writes and completions are not seen."""
    real_fsync = os.fsync
    synced: list[int] = []

    def wrapper(fd):
        synced.append(os.fstat(fd).st_ino)
        return real_fsync(fd)

    monkeypatch.setattr(filesystem_backend.os, "fsync", wrapper)
    return synced


def done_a_and_b(backend: FilesystemBackend) -> tuple[Job, Job]:
    a = make_job("a", "s", P + 1)
    b = make_job("b", "s", P + 2)
    finish(backend, a, b)
    return a, b


def test_filesystem_purge_syncs_done_once_when_it_removes_jobs(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """A purge that removes jobs syncs done/ once (B-10)."""
    backend = FilesystemBackend(tmp_path)
    done_a_and_b(backend)
    synced = record_syncs(monkeypatch)

    assert backend.purge_completed("s", CUTOFF, 10) == 2

    assert synced == [os.stat(tmp_path / "done").st_ino]


def test_filesystem_purge_does_not_count_a_job_file_a_concurrent_purger_removed(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """A job file another purger removes between listing and unlink is not
    counted; the jobs this purge removes are (B-10)."""
    backend = FilesystemBackend(tmp_path)
    a, b = done_a_and_b(backend)
    done = tmp_path / "done"
    a_file = done / filename_for_job(a)

    def race(real_unlink):
        real_unlink(a_file)
        real_unlink(done / "a.signal")

    fired = on_unlink(monkeypatch, a_file, race)

    assert backend.purge_completed("s", CUTOFF, 10) == 1

    assert fired
    assert completed_ids(backend, "s") == []
    for job in (a, b):
        assert not (done / filename_for_job(job)).exists()
        assert not (done / f"{job.id}.signal").exists()


def test_filesystem_purge_does_not_sync_when_a_concurrent_purger_removed_everything(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """When every candidate's job file is gone before this purge unlinks it,
    the purge removes nothing, returns 0 and does not sync done/ (B-10)."""
    backend = FilesystemBackend(tmp_path)
    a, b = done_a_and_b(backend)
    done = tmp_path / "done"

    def race(real_unlink):
        for job in (a, b):
            real_unlink(done / filename_for_job(job))
            real_unlink(done / f"{job.id}.signal")

    fired = on_unlink(monkeypatch, done / filename_for_job(a), race)
    synced = record_syncs(monkeypatch)

    assert backend.purge_completed("s", CUTOFF, 10) == 0

    assert fired
    assert synced == []


def test_filesystem_purge_counts_a_job_whose_signal_is_already_gone(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """A job whose signal vanishes after listing still counts once its job file
    is removed, and done/ is synced (B-10)."""
    backend = FilesystemBackend(tmp_path)
    a = make_job("a", "s", P + 1)
    finish(backend, a)
    done = tmp_path / "done"
    a_file = done / filename_for_job(a)
    fired = on_unlink(monkeypatch, a_file,
                      lambda real_unlink: real_unlink(done / "a.signal"))
    synced = record_syncs(monkeypatch)

    assert backend.purge_completed("s", CUTOFF, 10) == 1

    assert fired
    assert not a_file.exists()
    assert synced == [os.stat(done).st_ino]


@root_ignores_modes
def test_filesystem_purge_surfaces_an_unlink_failure_after_a_partial_removal(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """A job-file unlink that fails for a reason other than absence raises
    WriteFailed caused by the OS error; the jobs removed before it stay
    removed, the failed job keeps its file and signal, and done/ is still
    synced once for the removal already made (B-10)."""
    backend = FilesystemBackend(tmp_path)
    a, b = done_a_and_b(backend)
    done = tmp_path / "done"
    fired = on_unlink(monkeypatch, done / filename_for_job(b),
                      lambda real_unlink: os.chmod(done, 0o555))
    synced = record_syncs(monkeypatch)
    try:
        with pytest.raises(WriteFailed) as refused:
            backend.purge_completed("s", CUTOFF, 10)
    finally:
        os.chmod(done, 0o755)

    assert fired
    assert isinstance(refused.value.__cause__, PermissionError)
    assert synced == [os.stat(done).st_ino]
    assert completed_ids(backend, "s") == ["b"]
    assert (done / "b.signal").exists()
    assert not (done / filename_for_job(a)).exists()
    assert not (done / "a.signal").exists()


@root_ignores_modes
def test_filesystem_purge_does_not_sync_when_the_first_unlink_fails(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """When the first job-file unlink fails, the purge raises WriteFailed,
    removes nothing and does not sync done/ (B-10)."""
    backend = FilesystemBackend(tmp_path)
    done_a_and_b(backend)
    done = tmp_path / "done"
    synced = record_syncs(monkeypatch)
    os.chmod(done, 0o555)
    try:
        with pytest.raises(WriteFailed):
            backend.purge_completed("s", CUTOFF, 10)
    finally:
        os.chmod(done, 0o755)

    assert synced == []
    assert completed_ids(backend, "s") == ["a", "b"]


@root_ignores_modes
def test_filesystem_purge_surfaces_a_signal_unlink_failure_and_still_syncs(
        tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    """A signal unlink that fails raises WriteFailed after the job file is
    gone; the signal remains and done/ is synced for the removed job file
    (B-10)."""
    backend = FilesystemBackend(tmp_path)
    a = make_job("a", "s", P + 1)
    finish(backend, a)
    done = tmp_path / "done"
    fired = on_unlink(monkeypatch, done / "a.signal",
                      lambda real_unlink: os.chmod(done, 0o555))
    synced = record_syncs(monkeypatch)
    try:
        with pytest.raises(WriteFailed):
            backend.purge_completed("s", CUTOFF, 10)
    finally:
        os.chmod(done, 0o755)

    assert fired
    assert not (done / filename_for_job(a)).exists()
    assert (done / "a.signal").exists()
    assert synced == [os.stat(done).st_ino]


@root_ignores_modes
def test_filesystem_purge_surfaces_a_done_listing_failure(tmp_path: Path):
    """A done/ that cannot be listed raises QueueError, not the WriteFailed of
    an unlink failure (B-10)."""
    backend = FilesystemBackend(tmp_path)
    done_a_and_b(backend)
    done = tmp_path / "done"
    os.chmod(done, 0o000)
    try:
        with pytest.raises(QueueError) as refused:
            backend.purge_completed("s", CUTOFF, 10)
    finally:
        os.chmod(done, 0o755)

    assert not isinstance(refused.value, WriteFailed)


def test_filesystem_purge_of_a_missing_done_directory_removes_nothing(tmp_path: Path):
    """With no done/ directory there is nothing to purge: the purge returns 0
    (B-10)."""
    backend = FilesystemBackend(tmp_path)
    (tmp_path / "done").rmdir()

    assert backend.purge_completed("s", CUTOFF, 10) == 0


def test_filesystem_purge_skips_a_job_whose_id_is_not_a_path_component(tmp_path: Path):
    """A done/ job with id ``x/y`` stays even when a signal exists at the
    nested path its id would build (B-10, SPEC § 6)."""
    backend = FilesystemBackend(tmp_path)
    done = tmp_path / "done"
    planted = done / "planted-job"
    planted.write_bytes(encode_job(make_job("x/y", "s", P + 1)))
    (done / "x").mkdir()
    signal = done / "x" / "y.signal"
    signal.write_bytes(b"")

    assert backend.purge_completed("s", CUTOFF, 10) == 0

    assert planted.exists()
    assert signal.exists()
