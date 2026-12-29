import pytest

from queuekit import CounterExhausted, QueueError
from queuekit.advance_hlc import advance_hlc
from queuekit.job import HLC


@pytest.mark.parametrize(
    ("last_physical", "last_logical", "now_ms", "expected"),
    [
        pytest.param(100, 42, 101, HLC(101, 0, 7), id="wall-clock-ahead"),
        pytest.param(100, 42, 100, HLC(100, 43, 7), id="same-millisecond"),
        pytest.param(100, 42, 99, HLC(100, 43, 7), id="clock-behind"),
        pytest.param(100, 2147483647, 100, HLC(101, 0, 7),
                     id="carry-into-next-millisecond"),
    ],
)
def test_advance_hlc(last_physical, last_logical, now_ms, expected):
    assert advance_hlc(last_physical, last_logical, 7, now_ms) == expected


def test_advance_hlc_refuses_exhausted_counter():
    assert issubclass(CounterExhausted, QueueError)
    with pytest.raises(CounterExhausted):
        advance_hlc(9223372036854775807, 2147483647, 7, 100)
