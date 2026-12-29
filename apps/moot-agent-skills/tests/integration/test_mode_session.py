"""Tests for mode_session (hooks-src/mode_session.py).

Behaviour covered:
  session recovery re-arms the meter and reports recovery, and clear re-arms
      the meter and stop reminder before orientation.
"""

import os
import unittest
from unittest.mock import patch

from _hook_case import (
    FILE_MEMORY,
    HookCase,
    moot_hooks,
    sibling,
    tool_use_line,
)

RECOVERY_MESSAGE = sibling("session_messages").RECOVERY_MESSAGE
ORIENT_MESSAGE = sibling("session_messages").ORIENT_MESSAGE


class TestSessionRecovery(HookCase):
    """session recovery re-arms the meter and clear restores orientation."""

    def test_compact_source_prints_recovery_and_rearms_the_meter(self):
        moot_hooks.save_state(self.session_id, {"fired": [30, 50], "compacted": True,
                                                "unknown_reported": True})
        with patch.dict(os.environ, {"HOME": self.home}):
            output = self.capture(moot_hooks.mode_session,
                                  {"session_id": self.session_id, "source": "compact"})
        self.assertEqual(output.strip(),
                         RECOVERY_MESSAGE.format(session_id=self.session_id).strip())
        state = moot_hooks.load_state(self.session_id)
        self.assertEqual(state["fired"], [])
        self.assertFalse(state["compacted"])
        self.assertFalse(state["unknown_reported"])

    def test_startup_after_precompact_prints_recovery(self):
        handoff = "session/%s/handoff" % self.session_id
        path = self.transcript([tool_use_line(FILE_MEMORY, location=handoff, content="x")])
        self.capture(moot_hooks.mode_precompact,
                     {"session_id": self.session_id, "transcript_path": path})
        with patch.dict(os.environ, {"HOME": self.home}):
            output = self.capture(moot_hooks.mode_session,
                                  {"session_id": self.session_id, "source": "startup"})
        self.assertIn(RECOVERY_MESSAGE.format(session_id=self.session_id).strip(), output)
        self.assertNotIn(ORIENT_MESSAGE.strip(), output)
        self.assertFalse(moot_hooks.load_state(self.session_id)["compacted"])

    def test_clear_rearms_rungs_and_stop_nag_and_orients(self):
        moot_hooks.save_state(self.session_id, {"fired": [30], "stop_nagged": True})
        with patch.dict(os.environ, {"HOME": self.home}):
            output = self.capture(moot_hooks.mode_session,
                                  {"session_id": self.session_id, "source": "clear"})
        self.assertEqual(output.strip(), ORIENT_MESSAGE.strip())
        state = moot_hooks.load_state(self.session_id)
        self.assertEqual(state["fired"], [])
        self.assertFalse(state["stop_nagged"])


if __name__ == "__main__":
    unittest.main()
