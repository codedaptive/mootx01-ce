"""Integration coverage for hook behaviour shared with the agent-skills zone.

Integration, not unit: the hooks read and write real config, transcript and cache files under a TemporaryDirectory.
"""

import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest.mock import patch

_TESTS_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
_HOOKS_DIR = os.path.join(_TESTS_DIR, "..", "hooks")
sys.path.insert(0, os.path.abspath(_HOOKS_DIR))

import moot_hooks  # noqa: E402

RECALL = "mcp__plugin_mootx01_memory__moot_recall_precise"
FILE_MEMORY = "mcp__plugin_mootx01_memory__moot_file_memory"


def entry(block, sidechain=False):
    return {"isSidechain": sidechain, "message": {"content": [block]}}


def tool(name, **inputs):
    return {"type": "tool_use", "name": name, "input": inputs}


class HookZoneBehaviour(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="hook-zone-")
        self.addCleanup(self.temp.cleanup)
        self.home = self.temp.name
        self.cache = os.path.join(self.home, "cache")
        env = patch.dict(os.environ, {"HOME": self.home, "XDG_CACHE_HOME": self.cache,
                                      "MOOTX01_CONTEXT_WINDOW": "1000"})
        env.start()
        self.addCleanup(env.stop)
        daemon = patch.object(moot_hooks, "is_daemon_reachable", return_value=True)
        daemon.start()
        self.addCleanup(daemon.stop)
        self.sid = "unit-session"

    def capture(self, function, *args):
        output = io.StringIO()
        with redirect_stdout(output):
            function(*args)
        return output.getvalue()

    def transcript(self, *entries):
        path = os.path.join(self.home, "transcript.jsonl")
        with open(path, "w", encoding="utf-8") as stream:
            for item in entries:
                stream.write(json.dumps(item) + "\n")
        return path

    def state(self, value):
        directory = os.path.join(self.cache, "mootx01", "hooks")
        os.makedirs(directory, exist_ok=True)
        with open(os.path.join(directory, "mootx01-hooks-unit-session.json"),
                  "w", encoding="utf-8") as stream:
            json.dump(value, stream)

    def warning(self, servers):
        with open(os.path.join(self.home, ".claude.json"), "w", encoding="utf-8") as stream:
            json.dump({"mcpServers": servers}, stream)
        return self.capture(moot_hooks.warn_competing_direct_entry)

    def test_commit_subcommand_not_commit_in_arguments(self):
        commands = {
            "git diff -- src/commit.rs": False,
            "git show commit": False,
            "git log --grep=commit": False,
            "git --no-pager log commit": False,
            "git -C commit status": False,
            "git --git-dir commit log": False,
            "git --exec-path commit": False,
            "sudo git commit -m x": True,
            "/usr/bin/git commit": True,
            "git --git-dir .git commit": True,
            "git --work-tree /tmp/w commit -m x": True,
            "GIT_AUTHOR_NAME=x sudo git commit": True,
            "git commit>/dev/null": True,
        }
        actual = {command: bool(moot_hooks.GIT_COMMIT_PATTERN.search(command))
                  for command in commands}
        self.assertEqual(actual, commands)

    def test_new_approved_plan_rearms_reminder_but_same_plan_does_not(self):
        def approve(plan):
            return self.capture(moot_hooks.mode_plan_approved,
                                {"session_id": self.sid, "tool_input": {"plan": plan}})

        def commit():
            return self.capture(moot_hooks.mode_precommit_check,
                                {"session_id": self.sid,
                                 "tool_input": {"command": "git commit -m x"}})

        approve("# Plan A\nFirst plan")
        self.assertIn("plans/unknown-project/plan-a", commit())
        self.assertEqual(commit(), "")
        approve("# Plan A\nFirst plan")
        self.assertEqual(commit(), "")
        approve("# Plan B\nDifferent plan")
        self.assertIn("plans/unknown-project/plan-b", commit())
        self.assertEqual(commit(), "")

    def test_unrelated_memory_entry_does_not_warn(self):
        self.assertEqual(self.warning({"memory": {"command": "npx", "args": ["some-other-mcp"]}}), "")

    def test_other_estate_db_entry_does_not_warn(self):
        self.assertEqual(self.warning({"memory": {"command": "mootx01", "args": ["serve", "--db", "/x"]}}), "")

    def test_competing_stdio_and_loopback_warn_with_exact_wording(self):
        output = self.warning({
            "moot": {"command": "/usr/local/bin/mootx01", "args": ["serve"]},
            "old": {"url": "http://127.0.0.1:4242"},
            "mootx01": {"url": "http://127.0.0.1:4242"},
        })
        path = os.path.join(self.home, ".claude.json")
        self.assertEqual(output, (
            '[MOOTx01] MCP entry "moot" in ' + path + ' reaches the same MOOTx01 estate '
            'under a key other than `mootx01`, and may open a second connection. To '
            'fix it, keep one entry and remove the other by hand.\n'
            '[MOOTx01] MCP entry "old" in ' + path + ' reaches the same MOOTx01 estate '
            'under a key other than `mootx01`, and may open a second connection. To '
            'fix it, keep one entry and remove the other by hand.\n'))

    def test_memory_loopback_warning_uses_reference_wording(self):
        output = self.warning({"memory": {"url": "http://127.0.0.1:4242"}})
        self.assertIn('reaches the same MOOTx01 estate under a key other than `mootx01`, '
                      'and may open a second connection. To fix it, keep one entry and '
                      'remove the other by hand.', output)

    def test_stop_ignores_sidechain_only_tool_use(self):
        path = self.transcript(entry(tool(RECALL, query="x"), sidechain=True))
        self.assertEqual(self.capture(moot_hooks.mode_stop,
                                      {"session_id": self.sid, "transcript_path": path}), "")

    def test_stop_does_not_count_quoted_writeback(self):
        path = self.transcript(entry(tool(RECALL, query="x")),
                               entry({"type": "tool_result", "content": FILE_MEMORY}))
        output = self.capture(moot_hooks.mode_stop,
                              {"session_id": self.sid, "transcript_path": path})
        self.assertTrue(output, "main-session recall without a writeback must block")
        self.assertEqual(json.loads(output)["decision"], "block")

    def test_stop_does_not_count_sidechain_writeback(self):
        path = self.transcript(entry(tool(RECALL, query="x")),
                               entry(tool(FILE_MEMORY, location="notes/x"), sidechain=True))
        output = self.capture(moot_hooks.mode_stop,
                              {"session_id": self.sid, "transcript_path": path})
        self.assertTrue(output, "a subagent writeback must not satisfy the main session")
        self.assertEqual(json.loads(output)["decision"], "block")

    def test_handoff_requires_actual_tool_use_with_exact_location(self):
        location = "session/unit-session/handoff"
        cases = [
            entry({"type": "text", "text": FILE_MEMORY + " to " + location}),
            entry({"type": "tool_result", "content": FILE_MEMORY + " to " + location}),
            entry(tool(FILE_MEMORY, location="notes/x", content=location)),
            entry(tool(FILE_MEMORY, location=location, content="handoff")),
        ]
        actual = []
        for case in cases:
            path = self.transcript(case)
            actual.append(moot_hooks.handoff_filed(path, self.sid))
        self.assertEqual(actual, [False, False, False, True])

    def test_precompact_warns_for_handoff_quoted_in_text(self):
        path = self.transcript(entry({"type": "text", "text":
                                      FILE_MEMORY + " to session/unit-session/handoff"}))
        output = self.capture(moot_hooks.mode_precompact,
                              {"session_id": self.sid, "transcript_path": path})
        self.assertIn("no post-compact handoff was filed", output)
        self.assertIn("session/unit-session/handoff", output)

    def test_compacted_heal_prints_recovery_once_while_unmarked_heal_is_silent(self):
        path = self.transcript({"message": {"usage": {"input_tokens": 100}}})
        data = {"session_id": self.sid, "transcript_path": path}
        self.state({"fired": [30, 50, 70, 85], "compacted": False})
        self.assertEqual(self.capture(moot_hooks.mode_context, data), "")
        self.state({"fired": [30, 50, 70, 85], "compacted": True,
                    "unknown_reported": True})
        output = self.capture(moot_hooks.mode_context, data)
        self.assertIn("Context was just compacted", output)
        self.assertIn("session/unit-session/handoff", output)
        self.assertEqual(self.capture(moot_hooks.mode_context, data), "")

    def test_compacted_heal_rearms_unknown_model_warning(self):
        path = self.transcript({"message": {"usage": {"input_tokens": 100}}})
        self.state({"fired": [30, 50, 70, 85], "compacted": True,
                    "unknown_reported": True})
        self.capture(moot_hooks.mode_context, {"session_id": self.sid, "transcript_path": path})
        with patch.dict(os.environ):
            os.environ.pop("MOOTX01_CONTEXT_WINDOW", None)
            unknown = self.capture(moot_hooks.mode_context,
                                   {"session_id": self.sid, "transcript_path": path})
        self.assertIn("Context usage is UNKNOWN", unknown)
