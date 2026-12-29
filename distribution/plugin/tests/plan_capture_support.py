"""Shared setup for the plan-capture tests (test_plan_capture.py,
test_plan_capture_stdin.py, test_plan_state_privacy.py): the hook module on
sys.path, the two plan texts, and the PlanCase base.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.

Each test uses a unique session id and its own temp cwd, so the hook's
state file never leaks between tests. Printing is captured by patching
builtins.print; the daemon probe is patched reachable unless a test says
otherwise, so no test depends on a running mootx01.
"""
import hashlib
import json
import os
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

_HOOKS_DIR = os.path.join(os.path.dirname(__file__), "..", "hooks")
sys.path.insert(0, os.path.abspath(_HOOKS_DIR))

import moot_hooks  # noqa: E402

PLAN_A = "# Refactor Auth Flow\n\n1. Extract the token store.\n2. Add tests.\n"
PLAN_B = "# Ship The Meter\n\n1. Wire the hook.\n"


class PlanCase(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="moot-plan-")
        self.project = os.path.basename(self.dir)
        self.session_id = "test-%s" % uuid.uuid4().hex
        self.reachable = patch("moot_hooks.is_daemon_reachable", return_value=True)
        self.reachable.start()

    def tearDown(self):
        self.reachable.stop()
        try:
            os.remove(moot_hooks.state_path(self.session_id))
        except OSError:
            pass

    def run_mode(self, fn, data):
        printed = []
        with patch("builtins.print", side_effect=lambda *a, **k: printed.append(" ".join(str(x) for x in a))):
            fn(data)
        return printed

    def base(self, **extra):
        data = {"session_id": self.session_id, "cwd": self.dir}
        data.update(extra)
        return data

    def approve(self, plan):
        return self.run_mode(moot_hooks.mode_plan_approved,
                             self.base(tool_name="ExitPlanMode", tool_input={"plan": plan}))

    def file_to(self, location):
        return self.run_mode(moot_hooks.mode_plan_filed, self.base(
            tool_name="mcp__plugin_mootx01_memory__moot_file_memory",
            tool_input={"location": location, "content": "plan"}))

    def bash(self, command):
        return self.run_mode(moot_hooks.mode_precommit_check,
                             self.base(tool_name="Bash", tool_input={"command": command}))

    def injected(self, printed, event):
        """The one JSON document on stdout, checked for the injection shape the
        hooks reference gives for PreToolUse / PostToolUse, minus any decision
        field (the tool call must never be blocked)."""
        self.assertEqual(len(printed), 1, printed)
        doc = json.loads(printed[0])
        self.assertEqual(list(doc.keys()), ["hookSpecificOutput"], doc)
        out = doc["hookSpecificOutput"]
        self.assertEqual(out["hookEventName"], event)
        self.assertNotIn("permissionDecision", out)
        self.assertNotIn("decision", doc)
        return out["additionalContext"]

    def state(self):
        return moot_hooks.load_state(self.session_id)

    @staticmethod
    def digest(plan):
        return hashlib.sha256(plan.encode("utf-8")).hexdigest()[:12]
