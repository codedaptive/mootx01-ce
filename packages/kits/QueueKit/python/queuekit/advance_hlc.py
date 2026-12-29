"""The successor of a hybrid logical clock stamp (R-295).

Twin of SubstrateTypes' ``HLC.advanced()`` / ``HLCGenerator.send`` (Swift and
Rust), which Python has no port of.
"""

from __future__ import annotations

from .errors import CounterExhausted
from .job import HLC

# The wire bounds job.py's decoder enforces: logical is Int32, physical Int64.
_MAX_LOGICAL = 2**31 - 1
_MAX_PHYSICAL = 2**63 - 1


def advance_hlc(last_physical: int, last_logical: int, node_id: int,
                now_ms: int) -> HLC:
    """The next stamp after (last_physical, last_logical) at wall time now_ms.

    A full logical counter carries into the next millisecond, which may run
    ahead of the wall clock. Raises ``CounterExhausted`` when the last stamp
    is the largest representable one.
    """
    if now_ms > last_physical:
        return HLC(now_ms, 0, node_id)
    if last_logical < _MAX_LOGICAL:
        return HLC(last_physical, last_logical + 1, node_id)
    if last_physical < _MAX_PHYSICAL:
        return HLC(last_physical + 1, 0, node_id)
    raise CounterExhausted(
        f"no HLC successor after physical {last_physical}, "
        f"logical {last_logical}")
