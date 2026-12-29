import threading
import time

from queuekit import FilesystemBackend, HLC, Job, QueueClaimGate, filename_for_job


class Gate(QueueClaimGate):
    def __init__(self):
        self.open = threading.Event()
        self.lock = threading.Lock()
        self.calls = 0

    def may_claim(self) -> bool:
        with self.lock:
            self.calls += 1
        return self.open.is_set()


def test_filesystem_watch_retries_refused_claims_without_store_event(tmp_path):
    gate = Gate()
    backend = FilesystemBackend(tmp_path, node_id=1, claim_gate=gate)
    expected = ["job1", "job2", "job3"]
    jobs = [
        Job(id=job_id, stream_id="stream", submitted_at=HLC(index, 0, 1),
            priority=50, payload=b"")
        for index, job_id in enumerate(expected, start=1)
    ]
    for job in jobs:
        backend.write(job)

    received = []
    lock = threading.Lock()
    delivered = threading.Event()

    def handler(job, session):
        with lock:
            received.append(job.id)
            if len(received) >= 3:
                delivered.set()

    threading.Thread(target=backend.watch, args=(handler,), daemon=True).start()
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        with gate.lock:
            if gate.calls >= 2:
                break
        time.sleep(0.02)
    with gate.lock:
        assert gate.calls >= 2
    with lock:
        assert received == []
    assert {path.name for path in (tmp_path / "new").iterdir()} == {
        filename_for_job(job) for job in jobs
    }
    gate.open.set()
    assert delivered.wait(5)
    with lock:
        assert received == expected
