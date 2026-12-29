import pytest

from queuekit import (
    CounterExhausted,
    FilesystemBackend,
    HLC,
    Job,
    ObservationStatus,
    decode_signal,
    filename_for_job,
)


def _job():
    return Job(
        id="deadbeef000000000000000000000000",
        stream_id="x",
        submitted_at=HLC(1, 0, 1),
        priority=50,
        payload=b"",
    )


def test_complete_carries_counter_into_next_millisecond(tmp_path):
    backend = FilesystemBackend(tmp_path, node_id=7)
    job = _job()
    backend.write(job)
    assert [claimed.id for claimed, _ in backend.drain_available()] == [job.id]
    backend._hlc_last_physical = 4_102_444_800_000
    backend._hlc_last_logical = 2147483647

    backend.complete(job.id, ObservationStatus.DONE, [])

    signal = decode_signal((tmp_path / "done" / f"{job.id}.signal").read_bytes())
    assert signal.completed_at == HLC(4_102_444_800_001, 0, 7)


def test_complete_refuses_exhausted_counter(tmp_path):
    backend = FilesystemBackend(tmp_path, node_id=7)
    job = _job()
    backend.write(job)
    assert [claimed.id for claimed, _ in backend.drain_available()] == [job.id]
    job_path = tmp_path / "cur" / filename_for_job(job)
    job_bytes = job_path.read_bytes()
    backend._hlc_last_physical = 9223372036854775807
    backend._hlc_last_logical = 2147483647

    for _ in range(2):
        with pytest.raises(CounterExhausted):
            backend.complete(job.id, ObservationStatus.DONE, [])
        assert not (tmp_path / "done" / f"{job.id}.signal").exists()
        assert list((tmp_path / "done").iterdir()) == []
        assert job_path.read_bytes() == job_bytes
        assert list((tmp_path / "tmp").iterdir()) == []
