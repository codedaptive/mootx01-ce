"""Tests for mode_precompact (hooks-src/mode_precompact.py).

Behaviour covered:
  mode_precompact shows the user-visible effect of handoff_filed: quoted text
      in a transcript is not a filed handoff.
"""

import unittest

from _hook_case import (
    FILE_MEMORY,
    HookCase,
    moot_hooks,
    text_line,
    tool_use_line,
)


class TestPrecompactNotice(HookCase):
    """precompact says so when no handoff was really filed."""

    def test_precompact_warns_when_handoff_is_only_quoted_text(self):
        handoff = "session/%s/handoff" % self.session_id
        path = self.transcript([text_line("%s to %s" % (FILE_MEMORY, handoff))])
        output = self.capture(moot_hooks.mode_precompact,
                              {"session_id": self.session_id, "transcript_path": path})
        self.assertTrue(output.strip(), "precompact must warn that no handoff was filed")
        self.assertIn(self.session_id, output)

    def test_precompact_is_silent_when_handoff_was_filed(self):
        handoff = "session/%s/handoff" % self.session_id
        path = self.transcript([tool_use_line(FILE_MEMORY, location=handoff, content="x")])
        output = self.capture(moot_hooks.mode_precompact,
                              {"session_id": self.session_id, "transcript_path": path})
        self.assertEqual(output, "")


if __name__ == "__main__":
    unittest.main()
