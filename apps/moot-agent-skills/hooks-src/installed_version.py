import os
import shutil
import subprocess

from parse_version import parse_version
from update_check_constants import TIMEOUT_SECONDS
from version_re import VERSION_RE


def installed_version():
    """Return (parsed, display_string) for the local install, or None."""
    binary = os.environ.get("MOOTX01_BIN") or shutil.which("mootx01")
    if not binary:
        return None
    try:
        out = subprocess.run(
            [binary, "--version"],
            capture_output=True,
            text=True,
            timeout=TIMEOUT_SECONDS,
        )
        if out.returncode != 0:
            return None
        raw = (out.stdout or out.stderr or "").strip()
        match = VERSION_RE.search(raw)
        if not match:
            return None
        parsed = parse_version(match.group(0))
        if not parsed:
            return None
        return parsed, match.group(0)
    except Exception:
        return None
