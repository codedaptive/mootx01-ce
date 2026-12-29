from __future__ import annotations

from typing import Protocol


class QueueClaimGate(Protocol):

    def may_claim(self) -> bool:
        ...
