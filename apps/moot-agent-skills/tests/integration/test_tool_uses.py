"""Tests for tool_uses (hooks-src/tool_uses.py).

Behaviour covered:
  tool_uses yields subagent turns unless main_session_only=True.
"""

import unittest

from _hook_case import (
    FILE_MEMORY,
    HookCase,
    RECALL,
    sibling,
    sidechain_line,
    tool_use_line,
)

tool_uses = sibling("tool_uses").tool_uses


class TestToolUsesMainSession(HookCase):
    """tool_uses yields subagent turns by default and skips them with main_session_only."""

    def mixed_transcript(self):
        return self.transcript([
            tool_use_line(RECALL, query="x"),
            sidechain_line(tool_use_line(FILE_MEMORY, location="notes/sub", content="sub")),
            tool_use_line(FILE_MEMORY, location="notes/main", content="main"),
        ])

    def test_main_session_only_skips_subagent_turns(self):
        self.assertEqual(list(tool_uses(self.mixed_transcript(), main_session_only=True)), [
            (RECALL, {"query": "x"}),
            (FILE_MEMORY, {"location": "notes/main", "content": "main"}),
        ])

    def test_default_yields_subagent_turns_as_well(self):
        # The default keeps every tool_use, subagent turns included.
        self.assertEqual(list(tool_uses(self.mixed_transcript())), [
            (RECALL, {"query": "x"}),
            (FILE_MEMORY, {"location": "notes/sub", "content": "sub"}),
            (FILE_MEMORY, {"location": "notes/main", "content": "main"}),
        ])


if __name__ == "__main__":
    unittest.main()
