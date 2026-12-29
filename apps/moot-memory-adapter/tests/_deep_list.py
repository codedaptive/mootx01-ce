"""Builds a deeply nested Python list for the client-contract tests (not collected by pytest)."""

from _deep import _DEEP


def _deep_list(depth=_DEEP):
    """Return a Python list nested depth levels deep. Built iteratively, so it cannot recurse."""
    nested = []
    for _ in range(depth):
        nested = [nested]
    return nested
