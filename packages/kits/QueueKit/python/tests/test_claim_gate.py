from __future__ import annotations

import os

import pytest

from queuekit import HLC, FilesystemBackend, Job, QueueClaimGate, QueueKit, filesystem_backend

SUBMITTED = [("job-late", 30), ("job-first", 10), ("job-mid", 20)]
SUBMIT_ORDER = ["job-first", "job-mid", "job-late"]


class StandInGate(QueueClaimGate):
    def __init__(self, answer: bool):
        self.answer = answer
        self.asked = 0

    def may_claim(self) -> bool:
        self.asked += 1
        return self.answer


def open_queue(root, via: str, gate: StandInGate | None):
    if via == "QueueKit.drain":
        kit = QueueKit(root, claim_gate=gate)
        backend, drain = kit.backend, kit.drain
    else:
        backend = FilesystemBackend(root, claim_gate=gate)
        drain = backend.drain_available
    for job_id, physical in SUBMITTED:
        backend.write(Job(id=job_id, stream_id="s", submitted_at=HLC(physical, 0, 1),
                          priority=50, payload=b""))
    return backend, drain


VIAS = ["QueueKit.drain", "FilesystemBackend.drain_available"]


@pytest.mark.parametrize("via", VIAS)
@pytest.mark.parametrize("answer, claimed_ids, asks", [
    (None, SUBMIT_ORDER, None),
    (True, SUBMIT_ORDER, 1),
    (False, [], 1),
])
def test_drain_asks_the_gate_once(tmp_path, via, answer, claimed_ids, asks):
    gate = None if answer is None else StandInGate(answer)
    backend, drain = open_queue(tmp_path, via, gate)
    new_before = sorted(os.listdir(tmp_path / "new"))

    claimed = drain()

    assert [job.id for job, _ in claimed] == claimed_ids
    if gate is not None:
        assert gate.asked == asks
    if not claimed_ids:
        assert sorted(os.listdir(tmp_path / "new")) == new_before
        assert len(new_before) == 3
        assert backend.in_flight() == []


@pytest.mark.parametrize("via", VIAS)
def test_reopened_gate_claims_in_submit_order(tmp_path, via):
    gate = StandInGate(False)
    _, drain = open_queue(tmp_path, via, gate)

    assert drain() == []
    assert gate.asked == 1
    gate.answer = True
    claimed = drain()

    assert [job.id for job, _ in claimed] == SUBMIT_ORDER
    assert gate.asked == 2


class StopWatch(Exception):
    pass


@pytest.mark.parametrize("answer, first_sleep", [
    (False, 0.2),
    (True, 5.0),
    (None, 5.0),
])
def test_watch_sleeps_the_gate_retry_tick_after_a_refused_pass(tmp_path, monkeypatch,
                                                                answer, first_sleep):
    sleeps: list[float] = []

    def record_then_stop(seconds: float) -> None:
        sleeps.append(seconds)
        raise StopWatch

    monkeypatch.setattr(filesystem_backend.time, "sleep", record_then_stop)
    gate = None if answer is None else StandInGate(answer)
    backend = FilesystemBackend(tmp_path, claim_gate=gate)

    with pytest.raises(StopWatch):
        backend.watch(lambda job, session: None, poll_interval=5.0)

    assert sleeps == [first_sleep]
