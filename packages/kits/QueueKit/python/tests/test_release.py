from __future__ import annotations

import os

import pytest

from queuekit import HLC, FilesystemBackend, Job, ObservationStatus, QueueKit
from queuekit.errors import InvalidIdentifier, JobNotFound

SUBMITTED = [("job-late", 30), ("job-first", 10), ("job-mid", 20)]
SUBMIT_ORDER = [("job-first", "s", 10), ("job-mid", "s", 20), ("job-late", "s", 30)]


def open_queue(root, via: str):
    kit = QueueKit(root)
    backend = kit.backend
    for job_id, physical in SUBMITTED:
        backend.write(Job(id=job_id, stream_id="s", submitted_at=HLC(physical, 0, 1),
                          priority=50, payload=b""))
    if via == "QueueKit":
        return backend, kit.drain, kit.release
    return backend, backend.drain_available, backend.release


def summary(claimed):
    return [(job.id, job.stream_id, job.submitted_at.physical_time) for job, _ in claimed]


@pytest.mark.parametrize("via", ["QueueKit", "FilesystemBackend"])
def test_release_returns_claimed_jobs_to_new(tmp_path, via):
    backend, drain, release = open_queue(tmp_path, via)
    claimed = drain()

    for job, session in reversed(claimed):
        release(job.id, session)

    assert len(os.listdir(tmp_path / "new")) == 3
    assert os.listdir(tmp_path / "cur") == []
    assert [n for n in os.listdir(tmp_path / "done") if n.endswith(".signal")] == []
    assert backend.completed() == []
    assert summary(drain()) == SUBMIT_ORDER


@pytest.mark.parametrize("via", ["QueueKit", "FilesystemBackend"])
@pytest.mark.parametrize("job_id, error", [
    ("job-unknown", JobNotFound),
    ("job-first", JobNotFound),
    ("", InvalidIdentifier),
    ("../job-first", InvalidIdentifier),
])
def test_release_refusal_changes_nothing(tmp_path, via, job_id, error):
    _, _, release = open_queue(tmp_path, via)
    new_before = sorted(os.listdir(tmp_path / "new"))

    with pytest.raises(error):
        release(job_id, "session")

    assert sorted(os.listdir(tmp_path / "new")) == new_before
    assert os.listdir(tmp_path / "cur") == []


@pytest.mark.parametrize("via", ["QueueKit", "FilesystemBackend"])
@pytest.mark.parametrize("state, pending, completed", [
    ("released", 1, []),
    ("done", 0, ["job-first"]),
])
def test_release_refuses_released_or_completed(tmp_path, via, state, pending, completed):
    backend, drain, release = open_queue(tmp_path, via)
    job, session = drain()[0]
    if state == "released":
        release(job.id, session)
    else:
        backend.complete(job.id, ObservationStatus.DONE, [])

    assert len(os.listdir(tmp_path / "new")) == pending
    assert sorted(job.id for job in backend.in_flight()) == ["job-late", "job-mid"]
    assert [job.id for job in backend.completed()] == completed
    with pytest.raises(JobNotFound):
        release(job.id, session)
    assert len(os.listdir(tmp_path / "new")) == pending
    assert sorted(job.id for job in backend.in_flight()) == ["job-late", "job-mid"]
    assert [job.id for job in backend.completed()] == completed
