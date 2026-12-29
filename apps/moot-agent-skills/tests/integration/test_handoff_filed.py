"""Tests for handoff_filed (hooks-src/handoff_filed.py).

Behaviour covered:
  handoff_filed decides from parsed tool_use records only; quoted text in a
      transcript is not a tool call;
  handoff_filed still counts a handoff that a subagent filed.
"""

import unittest

from _hook_case import (
    FILE_MEMORY,
    HookCase,
    RECALL,
    sibling,
    sidechain_line,
    text_line,
    tool_use_line,
)

handoff_filed = sibling("handoff_filed").handoff_filed


class TestHandoffFiled(HookCase):
    """handoff_filed is true only for a real file_memory call to the handoff location."""

    def handoff_location(self):
        return "session/%s/handoff" % self.session_id

    def test_tool_use_to_handoff_location_counts(self):
        path = self.transcript([tool_use_line(FILE_MEMORY, location=self.handoff_location(),
                                              content="handoff body")])
        self.assertTrue(handoff_filed(path, self.session_id))

    def test_quoted_text_with_both_strings_does_not_count(self):
        path = self.transcript([text_line("I will file it with %s to %s"
                                          % (FILE_MEMORY, self.handoff_location()))])
        self.assertFalse(handoff_filed(path, self.session_id))

    def test_handoff_location_only_in_body_of_another_location_does_not_count(self):
        path = self.transcript([tool_use_line(FILE_MEMORY, location="plans/p/x",
                                              content="see " + self.handoff_location())])
        self.assertFalse(handoff_filed(path, self.session_id))

    def test_handoff_location_on_another_moot_tool_does_not_count(self):
        path = self.transcript([tool_use_line(RECALL, location=self.handoff_location())])
        self.assertFalse(handoff_filed(path, self.session_id))

    def test_handoff_filed_in_a_subagent_turn_still_counts(self):
        # handoff_filed keeps tool_uses' default, so the subagent rule of
        # transcript_flags does not reach it: a handoff is a handoff whichever turn filed it.
        path = self.transcript([sidechain_line(tool_use_line(
            FILE_MEMORY, location=self.handoff_location(), content="handoff body"))])
        self.assertTrue(handoff_filed(path, self.session_id))


if __name__ == "__main__":
    unittest.main()
