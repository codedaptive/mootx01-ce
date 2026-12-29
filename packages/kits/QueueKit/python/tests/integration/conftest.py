"""Shared fixtures for QueueKit integration tests."""

import pytest

from queuekit import ObservationStatus


@pytest.fixture
def lease_owner():
    def read_owner(root):
        return (root / "encode.drain.lease").read_bytes().decode("utf-8").split("\n", 1)[0]

    return read_owner


@pytest.fixture
def queue_operations():
    return {
        "complete": lambda backend: backend.complete("job-a", ObservationStatus.DONE, []),
        "release": lambda backend: backend.release("job-a", "session"),
        "in_flight": lambda backend: backend.in_flight(),
    }


def remove_cur(cur):
    cur.rmdir()


def replace_cur_with_file(cur):
    cur.rmdir()
    cur.write_bytes(b"")


@pytest.fixture
def cur_states():
    return {"missing": remove_cur, "regular_file": replace_cur_with_file}
