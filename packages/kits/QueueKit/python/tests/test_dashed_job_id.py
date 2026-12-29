"""Python FilesystemBackend.complete matches a job by its stored id, not by a
file-name suffix (QUEUEKIT_SPEC B-4).

A job file is named ``<HLC>-<stream>-<job id>``. A job id may contain "-", so
two different (stream, id) pairs can share a file-name tail: stream "x" with
id "a-b" and stream "x-a" with id "b" both end in "-x-a-b", and a name ending
in "-b" can belong to a job whose stored id is "a-b". complete() must read the
stored id of a candidate, and act only when it equals the requested id, before
it writes the signal or moves the job file.

Python has no batch completion, so this file covers the single complete() only.
It also checks that completing an already retired id raises JobNotFound.
"""

from __future__ import annotations

import os
import tempfile

import pytest

from queuekit import (
    FilesystemBackend,
    HLC,
    Job,
    ObservationStatus,
    filename_for_job,
)
from queuekit.errors import JobNotFound


def make_job(
    job_id: str = "deadbeef000000000000000000000000",
    stream_id: str = "x",
    phys: int = 1,
) -> Job:
    # Same construction as test_filesystem_backend.make_job. Callers pass a
    # distinct phys for each job that must not share a file name.
    return Job(
        id=job_id,
        stream_id=stream_id,
        submitted_at=HLC(physical_time=phys, logical_count=0, node_id=1),
        priority=50,
        payload=b"",
        extensions={},
    )


def test_complete_throws_job_not_found_for_suffix_only():
    # The only job in cur/ is stream "x", id "a-b". Its file name ends in "-b",
    # but its stored id is "a-b", not "b", so it is not a candidate for "b".
    # complete("b") must raise and leave every directory as it was: no signal
    # in done/ and the job still in cur/.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_job(job_id="a-b", stream_id="x", phys=1)
        backend.write(job)
        backend.drain_available()
        name = filename_for_job(job)

        with pytest.raises(JobNotFound):
            backend.complete("b", ObservationStatus.DONE, [])

        assert os.listdir(backend.cur_dir) == [name]
        assert os.listdir(backend.done_dir) == []
        assert not (backend.done_dir / "b.signal").exists()
        assert [(j.stream_id, j.id) for j in backend.in_flight()] == [("x", "a-b")]


def test_complete_routes_colliding_suffix_by_stored_id():
    # Both jobs in cur/ end in "-x-a-b": stream "x" with id "a-b" (phys 1) and
    # stream "x-a" with id "b" (phys 2). The physical times differ so the two
    # file names are not byte-identical; a second write of an identical name
    # finds the first still in new/ and raises RenameFailed (SPEC B-1), so the
    # test could not set up both jobs.
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        x_job = make_job(job_id="a-b", stream_id="x", phys=1)
        xa_job = make_job(job_id="b", stream_id="x-a", phys=2)
        backend.write(x_job)
        backend.write(xa_job)
        backend.drain_available()
        x_name = filename_for_job(x_job)
        xa_name = filename_for_job(xa_job)

        # Only the "x-a" job has stored id "b", so only it may move.
        backend.complete("b", ObservationStatus.DONE, [])

        assert os.listdir(backend.cur_dir) == [x_name]
        assert sorted(os.listdir(backend.done_dir)) == sorted([xa_name, "b.signal"])
        assert [(j.stream_id, j.id) for j in backend.in_flight()] == [("x", "a-b")]

        # Now only the "x" job has stored id "a-b", so it is the one that moves.
        backend.complete("a-b", ObservationStatus.DONE, [])

        assert os.listdir(backend.cur_dir) == []
        assert sorted(os.listdir(backend.done_dir)) == sorted(
            [xa_name, x_name, "b.signal", "a-b.signal"])
        assert backend.in_flight() == []


def test_complete_of_retired_id_raises_job_not_found():
    """Single-complete counterpart of the batch duplicate-id tests, not an R-14 twin.

    Single complete raises for a retired id; Filesystem batch skips it (SPEC B-4).
    """
    with tempfile.TemporaryDirectory() as tmp:
        backend = FilesystemBackend(tmp)
        job = make_job(job_id="a-b", stream_id="x", phys=1)
        backend.write(job)
        backend.drain_available()
        name = filename_for_job(job)
        assert os.listdir(backend.cur_dir) == [name]

        backend.complete("a-b", ObservationStatus.DONE, [])

        with pytest.raises(JobNotFound):
            backend.complete("a-b", ObservationStatus.DONE, [])

        assert os.listdir(backend.cur_dir) == []
        assert sorted(os.listdir(backend.done_dir)) == sorted([name, "a-b.signal"])
