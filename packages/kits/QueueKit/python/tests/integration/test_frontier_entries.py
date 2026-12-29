import pytest

from queuekit import FilesystemBackend
from queuekit.errors import JobNotFound, QueueError


@pytest.mark.parametrize("operation, cur_state, expected", [
    ("complete", "missing", JobNotFound),
    ("release", "missing", JobNotFound),
    ("in_flight", "missing", []),
    ("complete", "regular_file", QueueError),
    ("release", "regular_file", QueueError),
    ("in_flight", "regular_file", QueueError),
])
def test_cur_listing_outcome(tmp_path, queue_operations, cur_states, operation, cur_state, expected):
    backend = FilesystemBackend(tmp_path)
    cur_states[cur_state](tmp_path / "cur")
    call = queue_operations[operation]

    if expected == []:
        assert call(backend) == []
        return
    with pytest.raises(QueueError) as raised:
        call(backend)
    assert type(raised.value) is expected
