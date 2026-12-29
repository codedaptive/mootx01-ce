"""Join tooling's canonical/plugin hooks with moot-agent-skills' composed payloads.

The shipped bytes are the outcome: no hook is imported or executed here.
"""

from pathlib import Path
import unittest


_REPO = Path(__file__).resolve().parents[4]
_CANONICAL = _REPO / "tools/moot-packager/Data/canonical/hooks"
_COMPOSED = _REPO / "apps/moot-agent-skills/claude/.claude/hooks"
_PLUGIN = _REPO / "distribution/plugin/hooks"


class TestCrossZoneHookCopies(unittest.TestCase):
    def test_integration_canonical_composed_and_plugin_payloads_are_byte_equal(self):
        """Join HookComposer's shipped output with canonical and plugin payloads."""
        for name in ("moot_hooks.py", "moot_update_check.py"):
            with self.subTest(hook=name):
                canonical = (_CANONICAL / name).read_bytes()
                self.assertEqual(
                    (_COMPOSED / name).read_bytes(), canonical,
                    f"moot-agent-skills' composed {name} differs from canonical",
                )
                self.assertEqual(
                    (_PLUGIN / name).read_bytes(), canonical,
                    f"distribution/plugin's {name} differs from canonical",
                )
