"""Composing each hook source produces the exact shipped bytes.

Run with: make test-one DIR=apps/moot-agent-skills GROUP=integration
"""

from difflib import diff_bytes, unified_diff
from itertools import islice
from pathlib import Path

import pytest

from compose_hook import compose_hook


@pytest.mark.parametrize("entry", ["moot_hooks", "moot_update_check"])
def test_composed_hook_matches_shipped_bytes(entry):
    package = Path(__file__).resolve().parents[2]
    composed = compose_hook(package / "hooks-src" / f"{entry}.py").encode("utf-8")
    shipped = (package / "claude" / ".claude" / "hooks" / f"{entry}.py").read_bytes()
    if composed != shipped:
        diff = diff_bytes(
            unified_diff, shipped.splitlines(keepends=True), composed.splitlines(keepends=True),
            fromfile=b"shipped", tofile=b"composed", n=2,
        )
        excerpt = "\n".join(repr(line)[:300] for line in islice(diff, 12))
        pytest.fail(
            f"{entry} drifted; recompose the shipped file from hooks-src in "
            f"apps/moot-agent-skills:\n"
            f"python3 tests/integration/compose_hook.py hooks-src/{entry}.py > "
            f"claude/.claude/hooks/{entry}.py\n{excerpt}"
        )
