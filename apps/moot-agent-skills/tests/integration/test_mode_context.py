"""Tests for mode_context (hooks-src/mode_context.py).

Behaviour covered:
  mode_context re-arms its rungs when the context falls more than ten points
      below the highest rung fired, saves that state at once even when no rung
      is crossed, and does not re-arm on a drop of exactly ten points;
  an unknown model reports an unknown window once without a percentage.
"""

import os
import unittest
from unittest.mock import patch

from _hook_case import (
    context_usage_line,
    HookCase,
    moot_hooks,
    RUNG_MARKERS,
    sibling,
)

RECOVERY_MESSAGE = sibling("session_messages").RECOVERY_MESSAGE


class TestContextMeterSelfHeal(HookCase):
    """mode_context re-arms a rung once context falls more than ten points below
    the highest rung fired. A drop of exactly ten points does not re-arm it."""

    def setUp(self):
        super().setUp()
        # With a 1000-token window, input_tokens = pct * 10 reads back as exactly pct percent.
        window = patch.dict(os.environ, {"MOOTX01_CONTEXT_WINDOW": "1000"})
        window.start()
        self.addCleanup(window.stop)

    def meter(self, pct):
        """Run mode_context with the context `pct` percent full; return what it printed."""
        path = self.transcript([context_usage_line(pct * 10)])
        return self.capture(moot_hooks.mode_context,
                            {"session_id": self.session_id, "transcript_path": path})

    def fired(self):
        """The rungs recorded as fired in this session's state file."""
        return moot_hooks.load_state(self.session_id)["fired"]

    def assertOnlyRung(self, output, rung):
        """`output` is the message for `rung` and for no other rung."""
        self.assertIn(RUNG_MARKERS[rung], output,
                      "expected the rung-%d message, got %r" % (rung, output))
        for other, marker in RUNG_MARKERS.items():
            if other != rung:
                self.assertNotIn(marker, output,
                                 "rung-%d printed together with rung-%d" % (other, rung))

    def test_rearm_sequence_heals_then_fires_the_highest_new_rung(self):
        self.assertOnlyRung(self.meter(30), 30)
        self.assertEqual(self.fired(), [30])

        self.assertOnlyRung(self.meter(55), 50)
        self.assertEqual(self.fired(), [30, 50])

        self.assertEqual(self.meter(55), "", "the same level again must print nothing")

        # A fall to 15% is more than ten points below 50, so the fired set heals at
        # once. Nothing is crossed and the compacted flag is unset, so nothing is
        # printed, but the healed state must still be saved to disk.
        self.assertEqual(self.meter(15), "", "a fall with no rung crossed must print nothing")
        state = moot_hooks.load_state(self.session_id)
        self.assertEqual(state["fired"], [], "the heal must be saved to disk at once")
        self.assertFalse(state["compacted"], "the heal must clear the compacted flag")

        # 75% crosses 30, 50 and 70 together: only the highest, 70, is announced.
        self.assertOnlyRung(self.meter(75), 70)
        self.assertEqual(self.fired(), [30, 50, 70])

    def test_heal_that_finds_compacted_set_prints_the_recovery_message(self):
        """PreCompact set `compacted` and SessionStart(compact) never ran: the heal
        is the only place the compaction shows, so it prints RECOVERY_MESSAGE, resets
        unknown_reported as mode_session does, and clears the flag."""
        self.assertOnlyRung(self.meter(55), 50)
        state = moot_hooks.load_state(self.session_id)
        state["compacted"] = True
        state["unknown_reported"] = True
        moot_hooks.save_state(self.session_id, state)

        output = self.meter(15)
        self.assertEqual(output.strip(),
                         RECOVERY_MESSAGE.format(session_id=self.session_id).strip())
        state = moot_hooks.load_state(self.session_id)
        self.assertEqual(state["fired"], [])
        self.assertFalse(state["compacted"])
        self.assertFalse(state["unknown_reported"])
        self.assertEqual(self.meter(15), "", "the recovery message is printed once")

    def test_rung_70_is_announced_again_after_a_heal(self):
        self.assertOnlyRung(self.meter(75), 70)
        self.assertEqual(self.meter(15), "")
        self.assertOnlyRung(self.meter(75), 70)
        self.assertEqual(self.fired(), [30, 50, 70])

    def test_drop_of_exactly_ten_points_does_not_rearm(self):
        self.assertOnlyRung(self.meter(55), 50)
        self.assertEqual(self.meter(40), "", "40% is exactly ten below rung 50: no heal")
        self.assertEqual(self.fired(), [30, 50])

    def test_drop_of_more_than_ten_points_heals_to_the_rungs_still_reached(self):
        self.assertOnlyRung(self.meter(55), 50)
        self.assertEqual(self.meter(39), "",
                         "39% is more than ten below rung 50: heal, and print nothing")
        self.assertEqual(self.fired(), [30], "at 39% only rung 30 is still reached")
        self.assertOnlyRung(self.meter(50), 50)
        self.assertEqual(self.fired(), [30, 50])


class TestUnknownWindow(HookCase):
    """unknown model windows are reported once without a percentage."""

    def test_unknown_model_reports_unknown_once_and_no_percentage(self):
        data = {"session_id": self.session_id,
                "transcript_path": self.transcript([context_usage_line(1000)])}
        with patch.dict(os.environ):
            os.environ.pop("MOOTX01_CONTEXT_WINDOW", None)
            output = self.capture(moot_hooks.mode_context, data)
            self.assertIn("UNKNOWN", output)
            self.assertNotIn("%", output)
            self.assertEqual(self.capture(moot_hooks.mode_context, data), "")


if __name__ == "__main__":
    unittest.main()
