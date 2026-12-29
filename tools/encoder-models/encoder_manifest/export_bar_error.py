from __future__ import annotations

from .manifest_error import ManifestError


class ExportBarError(ManifestError):
    """A two-asset pair's accuracy against float32 is unmeasured or misses its bar.

    The CLI exits 3 on it, as export-coreai.py does when an entrypoint misses
    its bar, so a caller tells a failed measurement from a malformed manifest
    (exit 1).
    """
