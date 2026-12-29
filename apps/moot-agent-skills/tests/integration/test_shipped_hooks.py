"""Prove integration tests load and pass against the shipped single-file hooks.

The child suite ignores this file to avoid recursively starting itself.
"""

import os
from pathlib import Path
import re
import subprocess
import sys


INTEGRATION_DIR = Path(__file__).resolve().parent
SHIPPED_HOOKS_DIR = INTEGRATION_DIR.parent.parent / "claude" / ".claude" / "hooks"


def test_integration_loaders_use_shipped_hooks():
    probe = subprocess.run(
        [
            sys.executable,
            "-c",
            "import _hook_case, _update_check_case, test_context_meter_tail_read\n"
            "print(_hook_case.moot_hooks.__file__)\n"
            "print(_update_check_case.load_hook_module().__file__)\n"
            "print(test_context_meter_tail_read.tail_read.__file__)\n",
        ],
        cwd=INTEGRATION_DIR,
        env={**os.environ, "MOOT_HOOKS_DIR": str(SHIPPED_HOOKS_DIR)},
        capture_output=True,
        text=True,
        timeout=600,  # Hang guard, not a speed check.
    )
    assert probe.returncode == 0, probe.stderr
    assert [Path(path).resolve() for path in probe.stdout.splitlines()] == [
        (SHIPPED_HOOKS_DIR / "moot_hooks.py").resolve(),
        (SHIPPED_HOOKS_DIR / "moot_update_check.py").resolve(),
        (SHIPPED_HOOKS_DIR / "moot_hooks.py").resolve(),
    ]


def test_integration_suite_passes_with_shipped_hooks():
    suite = subprocess.run(
        [
            sys.executable, "-m", "pytest", str(INTEGRATION_DIR),
            f"--ignore={Path(__file__).resolve()}", "-q", "-p", "no:cacheprovider",
        ],
        cwd=INTEGRATION_DIR,
        env={**os.environ, "MOOT_HOOKS_DIR": str(SHIPPED_HOOKS_DIR)},
        capture_output=True,
        text=True,
        timeout=600,  # Hang guard, not a speed check.
    )
    assert suite.returncode == 0, suite.stdout + suite.stderr
    summary = suite.stdout.splitlines()[-1]
    assert re.search(r"\b[1-9]\d* passed\b", summary), summary
    assert not re.search(r"\b\d+ (?:failed|errors?)\b", summary), summary
