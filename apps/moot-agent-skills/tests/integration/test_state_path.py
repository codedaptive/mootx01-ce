"""Tests for state_path (hooks-src/state_path.py) and the state
file save_state writes there.

Behaviour covered:
  state paths stay inside the private hooks directory, and its files are private.
"""

import os
import stat
import unittest

from _hook_case import (
    HookCase,
    moot_hooks,
    sibling,
)

state_path = sibling("state_path").state_path


class TestStateFile(HookCase):
    """state paths stay inside the hooks directory and state files are private."""

    def test_session_id_cannot_leave_the_state_dir(self):
        path = state_path("../../evil/x")
        self.assertEqual(os.path.dirname(path),
                         os.path.join(os.environ["XDG_CACHE_HOME"], "mootx01", "hooks"))
        self.assertEqual(os.path.basename(path), "mootx01-hooks-evilx.json")

    def test_state_dir_and_file_are_private(self):
        moot_hooks.save_state(self.session_id, {"fired": [30]})
        path = state_path(self.session_id)
        for entry in (os.path.dirname(path), path):
            with self.subTest(path=entry):
                self.assertEqual(stat.S_IMODE(os.stat(entry).st_mode) & 0o077, 0)


if __name__ == "__main__":
    unittest.main()
