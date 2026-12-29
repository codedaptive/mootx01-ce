"""Tests for hooks-src/moot_hooks.py: mode_stop, mode_plan_approved
and main, which stay in that file, and the wording of its context-meter and
recovery messages.

Behaviour covered:
  mode_stop decides from parsed tool_use records only, through
      transcript_flags; quoted text in a transcript is not a tool call;
  transcript_flags, and so mode_stop, decide from the main session only: a
      subagent turn (top-level isSidechain) is neither the session's MOOTx01
      use nor its writeback;
  the pre-commit reminder, given once per approved plan, re-arms when a new
      plan is approved;
  every checkpoint rung and the post-compact recovery message say to file
      restricted or secret material at the sensitivity it was recalled under;
  stop blocks once until re-armed and stays silent during continuation or daemon outage;
  plan approval names its project and slug, and only filing under plans clears
      the pending plan before a commit;
  selected hook entry points exit zero and print nothing on stdout for invalid input.

Each test gets a private XDG_CACHE_HOME so hook state never leaks between
tests. In-process tests patch the daemon probe; invalid-input subprocesses do not probe it.

Run with: make test-one DIR=apps/moot-agent-skills GROUP=integration
"""

import json
import os
import subprocess
import sys
import unittest
from unittest.mock import patch

from _hook_case import (
    FILE_MEMORY,
    GRANT_SENTENCE,
    HANDOFF_GRANT_SENTENCE,
    HookCase,
    moot_hooks,
    _one_line,
    PLAN_A,
    PLAN_B,
    QUOTED_FILE_MEMORY,
    RECALL,
    sibling,
    sidechain_line,
    tool_result_line,
    tool_use_line,
)

MESSAGES = sibling("context_meter_data").MESSAGES
RECOVERY_MESSAGE = sibling("session_messages").RECOVERY_MESSAGE


class TestStopBlock(HookCase):
    """mode_stop asks for a writeback only on real tool use."""

    def stop_output(self, lines):
        return self.capture(moot_hooks.mode_stop, {
            "session_id": self.session_id, "transcript_path": self.transcript(lines)})

    def assertBlocks(self, output):
        self.assertTrue(output.strip(), "mode_stop printed nothing, expected a block decision")
        self.assertEqual(json.loads(output).get("decision"), "block")

    def test_stop_blocks_when_recall_is_the_only_moot_activity(self):
        self.assertBlocks(self.stop_output([tool_use_line(RECALL, query="x")]))

    def test_stop_blocks_when_writeback_name_is_only_quoted_in_a_tool_result(self):
        self.assertBlocks(self.stop_output([
            tool_use_line(RECALL, query="x"),
            tool_result_line("docs mention " + QUOTED_FILE_MEMORY),
        ]))

    def test_stop_blocks_when_the_only_writeback_was_made_by_a_subagent(self):
        # A writeback in a subagent turn does not satisfy the main session's check.
        self.assertBlocks(self.stop_output([
            tool_use_line(RECALL, query="x"),
            sidechain_line(tool_use_line(FILE_MEMORY, location="notes/x", content="durable")),
        ]))

    def test_stop_is_silent_when_moot_use_was_only_by_a_subagent(self):
        # A subagent's MOOTx01 use does not make the main session block.
        self.assertEqual(self.stop_output([sidechain_line(tool_use_line(RECALL, query="x"))]),
                         "", "a subagent's MOOTx01 use must not make the main session block")


class TestPlanRearm(HookCase):
    """The reminder fires once per approved plan, re-arming for a new plan."""

    def approve(self, plan):
        return self.capture(moot_hooks.mode_plan_approved,
                            {"session_id": self.session_id, "tool_input": {"plan": plan}})

    def file_to(self, location):
        return self.capture(moot_hooks.mode_plan_filed,
                            {"session_id": self.session_id,
                             "tool_input": {"location": location, "content": "plan"}})

    def commit(self):
        return self.capture(moot_hooks.mode_precommit_check,
                            {"session_id": self.session_id,
                             "tool_input": {"command": "git commit -m x"}})

    def test_approving_a_new_plan_rearms_the_reminder(self):
        self.approve(PLAN_A)
        self.assertTrue(self.commit().strip(), "first commit under plan A must remind")
        self.assertEqual(self.commit(), "", "second commit under plan A must stay silent")
        self.approve(PLAN_B)
        self.assertTrue(self.commit().strip(),
                        "approving a new plan (B) must re-arm the reminder")

    def test_reapproving_the_pending_plan_does_not_rearm(self):
        self.approve(PLAN_A)
        self.commit()
        self.approve(PLAN_A)
        self.assertEqual(self.commit(), "",
                         "re-approving the same pending plan must not re-arm the reminder")

    def test_reapproving_a_filed_plan_does_not_rearm(self):
        self.approve(PLAN_A)
        self.commit()
        self.file_to("plans/unknown-project/refactor-auth-flow")
        self.approve(PLAN_A)
        self.assertEqual(self.commit(), "",
                         "re-approving an already filed plan is not a new plan")


class TestGrantWording(HookCase):
    """The checkpoint and recovery messages say how to file grant-recalled material."""

    def test_every_rung_names_the_sensitivity_to_file_at(self):
        self.assertEqual(sorted(MESSAGES), [30, 50, 70, 85])
        for rung in sorted(MESSAGES):
            text = _one_line(MESSAGES[rung].format(pct=50, session_id=self.session_id))
            self.assertIn(GRANT_SENTENCE, text, "rung %d lacks the grant sentence" % rung)
            self.assertNotIn("highest tier you read", text,
                             "rung %d still has the old wording" % rung)
            self.assertNotIn("leave that material out", text,
                             "rung %d still has the old wording" % rung)

    def test_recovery_message_names_the_grant_a_restricted_handoff_needs(self):
        text = _one_line(RECOVERY_MESSAGE.format(session_id=self.session_id))
        self.assertIn(HANDOFF_GRANT_SENTENCE, text)


class TestStopOnce(HookCase):
    """stop blocks once until re-armed and stays silent during continuation or outage."""

    def test_stop_blocks_once_per_session(self):
        data = {"session_id": self.session_id,
                "transcript_path": self.transcript([tool_use_line(RECALL, query="x")])}
        self.assertEqual(json.loads(self.capture(moot_hooks.mode_stop, data))["decision"], "block")
        self.assertEqual(self.capture(moot_hooks.mode_stop, data), "")

    def test_stop_is_silent_when_stop_hook_active(self):
        data = {"session_id": self.session_id, "stop_hook_active": True,
                "transcript_path": self.transcript([tool_use_line(RECALL, query="x")])}
        self.assertEqual(self.capture(moot_hooks.mode_stop, data), "")

    def test_stop_is_silent_when_daemon_unreachable(self):
        data = {"session_id": self.session_id,
                "transcript_path": self.transcript([tool_use_line(RECALL, query="x")])}
        with patch("moot_hooks.is_daemon_reachable", return_value=False):
            self.assertEqual(self.capture(moot_hooks.mode_stop, data), "")
        self.assertFalse(moot_hooks.load_state(self.session_id).get("stop_nagged"))


class TestPlanCapture(HookCase):
    """plan approval names its location and filing under plans clears it."""

    def test_approval_names_the_project_and_plan_slug_location(self):
        proj = os.path.join(os.path.realpath(self.root), "proj-x")
        os.makedirs(proj)
        with patch.dict(os.environ, {"GIT_CEILING_DIRECTORIES": os.path.realpath(self.root)}):
            os.environ.pop("GIT_DIR", None)
            os.environ.pop("GIT_WORK_TREE", None)
            output = self.capture(moot_hooks.mode_plan_approved,
                                  {"session_id": self.session_id, "cwd": proj,
                                   "tool_input": {"plan": PLAN_A}})
        hook_output = json.loads(output)["hookSpecificOutput"]
        self.assertIn("plans/proj-x/refactor-auth-flow", hook_output["additionalContext"])
        self.assertEqual(hook_output["hookEventName"], "PostToolUse")

    def test_commit_after_the_plan_is_filed_is_silent(self):
        self.capture(moot_hooks.mode_plan_approved,
                     {"session_id": self.session_id, "tool_input": {"plan": PLAN_A}})
        self.capture(moot_hooks.mode_plan_filed,
                     {"session_id": self.session_id,
                      "tool_input": {"location": "plans/unknown-project/refactor-auth-flow"}})
        output = self.capture(moot_hooks.mode_precommit_check,
                              {"session_id": self.session_id,
                               "tool_input": {"command": "git commit -m x"}})
        self.assertEqual(output, "")

    def test_filing_outside_plans_leaves_the_plan_pending(self):
        self.capture(moot_hooks.mode_plan_approved,
                     {"session_id": self.session_id, "tool_input": {"plan": PLAN_A}})
        self.capture(moot_hooks.mode_plan_filed,
                     {"session_id": self.session_id, "tool_input": {"location": "notes/x"}})
        output = self.capture(moot_hooks.mode_precommit_check,
                              {"session_id": self.session_id,
                               "tool_input": {"command": "git commit -m x"}})
        hook_output = json.loads(output)["hookSpecificOutput"]
        self.assertEqual(hook_output["hookEventName"], "PreToolUse")
        self.assertIn("plans/unknown-project/refactor-auth-flow", hook_output["additionalContext"])


class TestHookExitsZero(HookCase):
    """selected hook entry points exit zero with empty stdout on invalid input."""

    def test_invalid_input_exits_zero_without_output(self):
        env = {"PATH": os.environ.get("PATH", ""), "HOME": self.home,
               "XDG_CACHE_HOME": os.path.join(self.root, "cache")}
        for mode in ("no-such-mode", "context", "precommit-check", "plan-filed"):
            with self.subTest(mode=mode):
                result = subprocess.run([sys.executable, os.path.abspath(moot_hooks.__file__), mode],
                                        input="not json", env=env, capture_output=True,
                                        text=True, timeout=60)
                self.assertEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
