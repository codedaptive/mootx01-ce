from __future__ import annotations

import os
from pathlib import Path

from .errors import QueueError


def frontier_entries(dir: Path, probe: str) -> list[str]:
    try:
        return os.listdir(dir)
    except FileNotFoundError:
        return []
    except OSError as e:
        raise QueueError(f"backend unavailable: {probe} list {dir.name}/: {e}") from e
