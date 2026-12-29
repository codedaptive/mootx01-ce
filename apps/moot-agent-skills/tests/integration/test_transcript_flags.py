"""Tests for transcript_flags (hooks-src/transcript_flags.py).

Behaviour covered:
  transcript_flags decides from parsed tool_use records only; quoted text in
      a transcript is not a tool call;
  transcript_flags decides from the main session only: a subagent turn
      (top-level isSidechain) is neither the session's MOOTx01 use nor its
      writeback.
"""

import json
import unittest

from _hook_case import (
    FILE_MEMORY,
    HookCase,
    moot_hooks,
    QUOTED_FILE_MEMORY,
    RECALL,
    sidechain_line,
    text_line,
    tool_result_line,
    tool_use_line,
)


class TestTranscriptFlags(HookCase):
    """transcript_flags reads tool_use records, not quoted text."""

    def test_recall_alone_is_use_without_writeback(self):
        path = self.transcript([tool_use_line(RECALL, query="x")])
        self.assertEqual(moot_hooks.transcript_flags(path), (True, False))

    def test_recall_then_file_memory_is_use_with_writeback(self):
        path = self.transcript([
            tool_use_line(RECALL, query="x"),
            tool_use_line(FILE_MEMORY, location="notes/x", content="durable"),
        ])
        self.assertEqual(moot_hooks.transcript_flags(path), (True, True))

    def test_writeback_name_quoted_in_tool_result_is_not_a_writeback(self):
        path = self.transcript([
            tool_use_line(RECALL, query="x"),
            tool_result_line("the docs name " + QUOTED_FILE_MEMORY + " as a tool"),
        ])
        self.assertEqual(moot_hooks.transcript_flags(path), (True, False))

    def test_plain_text_quoting_recall_is_not_tool_use(self):
        path = self.transcript([
            "a plain, unparseable line that mentions " + RECALL,
            text_line("I will call " + RECALL + " once the daemon is up"),
        ])
        self.assertEqual(moot_hooks.transcript_flags(path), (False, False))

    def test_unparseable_lines_are_ignored(self):
        path = self.transcript([FILE_MEMORY + " typed as raw text, not JSON"])
        self.assertEqual(moot_hooks.transcript_flags(path), (False, False))

    def test_non_string_tool_name_is_ignored(self):
        # `name` must be a string; a list that contains the marker does not count.
        path = self.transcript([json.dumps({"message": {"content": [
            {"type": "tool_use", "name": [FILE_MEMORY], "input": {}}]}})])
        self.assertEqual(moot_hooks.transcript_flags(path), (False, False))

    def test_moot_use_only_in_a_subagent_turn_is_not_session_use(self):
        # Subagent turns are not the session's own tool use.
        path = self.transcript([sidechain_line(tool_use_line(RECALL, query="x"))])
        self.assertEqual(moot_hooks.transcript_flags(path), (False, False))

    def test_writeback_only_in_a_subagent_turn_is_not_a_session_writeback(self):
        # A subagent's file_memory does not count as the session's writeback.
        path = self.transcript([
            tool_use_line(RECALL, query="x"),
            sidechain_line(tool_use_line(FILE_MEMORY, location="notes/x", content="durable")),
        ])
        self.assertEqual(moot_hooks.transcript_flags(path), (True, False))


if __name__ == "__main__":
    unittest.main()
