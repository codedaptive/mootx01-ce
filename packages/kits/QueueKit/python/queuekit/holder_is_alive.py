"""Liveness of a drain lease holder from its `pid-<n>-...` owner token."""

from __future__ import annotations

import os
import sys


def _parse_i32(text: str) -> int | None:
    digits = text[1:] if text[:1] in ("+", "-") else text
    if not digits or not (digits.isascii() and digits.isdigit()):
        return None
    return value if -(2**31) <= (value := int(text)) < 2**31 else None


def _holder_is_alive(owner: str) -> bool:
    parts = owner.split("-", 2)
    if parts[0] != "pid" or len(parts) < 2:
        return True
    pid = _parse_i32(parts[1])
    if pid is None or os.name != "posix":
        return True
    if sys.platform.startswith("linux"):
        return os.path.exists(f"/proc/{pid}")
    try:
        os.kill(pid, 0)
    except OSError as err:
        return isinstance(err, PermissionError)
    return True
