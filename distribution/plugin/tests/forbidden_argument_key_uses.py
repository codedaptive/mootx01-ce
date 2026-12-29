"""The v1-only argument key check for the catalog-parity tests.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
from argument_uses import _argument_uses
from catalog_support import _V1_FORBIDDEN_ARGUMENT_KEYS


def _forbidden_argument_key_uses(path: str, catalog: dict) -> list[str]:
    """Return one string per v1-only top-level argument key used in `path`."""
    uses, _ = _argument_uses(path, catalog)
    return [
        f"{use.file}:{use.line}: tool '{use.tool}' uses v1 argument key '{key}'"
        for use in uses
        for key in use.obj if key in _V1_FORBIDDEN_ARGUMENT_KEYS
    ]
