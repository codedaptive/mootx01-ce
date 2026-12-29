"""Tests for moot_hooks.py — each plan-capture mode run as a script exits
zero and prints nothing on empty or malformed stdin.

Run with:
    python3 -m unittest discover -s distribution/plugin/tests -p "test_*.py"
"""
import os
import subprocess
import sys
import unittest

from plan_capture_support import moot_hooks


class TestMainIsSilentOnBadStdin(unittest.TestCase):

    def test_each_mode_exits_zero_silently_on_empty_or_malformed_stdin(self):
        script = os.path.abspath(moot_hooks.__file__)
        for mode in ("plan-approved", "plan-filed", "precommit-check"):
            for stdin in ("", "not json", "[]", '{"tool_input": "x"}'):
                result = subprocess.run([sys.executable, script, mode], input=stdin,
                                        capture_output=True, text=True, timeout=20)
                self.assertEqual(result.returncode, 0, (mode, stdin, result.stderr))
                self.assertEqual(result.stdout, "", (mode, stdin))


if __name__ == "__main__":
    unittest.main()
