from __future__ import annotations

import re

from .manifest_error import ManifestError

# A shape name is a token, r<rows>_l<length>; zero-padded or zero counts are
# not ladder shapes, so each count is a positive decimal with no leading zero.
_SHAPE = re.compile(r"r([1-9][0-9]*)_l([1-9][0-9]*)")


def shape_size(shape: str) -> tuple[int, int]:
    """Return the (rows, length) a SHAPE_LADDER name stands for.

    "r16_l128" gives (16, 128). Raises ManifestError for anything that is not
    exactly r<rows>_l<length> with positive decimal integers.
    """
    match = _SHAPE.fullmatch(shape)
    if match is None:
        raise ManifestError(f"shape {shape!r} is not r<rows>_l<length> with positive integers")
    return int(match[1]), int(match[2])
