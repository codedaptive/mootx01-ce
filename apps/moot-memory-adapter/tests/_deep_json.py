"""Builds the JSON text of a deeply nested list for the client-contract tests (not collected by pytest)."""

from _deep import _DEEP


def _deep_json(depth=_DEEP):
    """Return the JSON text of a list nested depth levels deep, as bytes for the stub."""
    return b"[" * depth + b"]" * depth
