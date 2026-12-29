"""Tests for hooks-src/is_recent.py, through the update check hook.

Behaviour covered:
  a corrupt `checked_at` value counts as stale, so the release fetch runs.

The hook runs as a subprocess with a clean environment (UpdateCheckCase).

Run with: make test-one DIR=apps/moot-agent-skills GROUP=integration
"""

import unittest

from _update_check_case import UpdateCheckCase


class TestCorruptCheckedAt(UpdateCheckCase):
    """a checked_at that is not a usable timestamp counts as stale."""

    def stale_run(self, checked_at):
        self.write_cache({"checked_at": checked_at})
        return self.run_hook(self.release_url({"tag_name": "v9.9.9"}), force=False)

    def assert_treated_as_stale(self, result):
        self.assertEqual(result.returncode, 0, "stderr:\n" + result.stderr)
        self.assertIn("9.9.9", result.stdout,
                      "the fetch must run, so the newer release is announced")

    def test_string_checked_at_is_stale(self):
        self.assert_treated_as_stale(self.stale_run("garbage"))

    def test_list_checked_at_is_stale(self):
        self.assert_treated_as_stale(self.stale_run([1]))

    def test_object_checked_at_is_stale(self):
        self.assert_treated_as_stale(self.stale_run({"t": 1}))

    def test_infinite_checked_at_is_stale(self):
        # Infinity makes now - checked_at negative, which a naive throttle reads as fresh.
        self.assert_treated_as_stale(self.stale_run(float("inf")))

    def test_nan_checked_at_is_stale(self):
        self.assert_treated_as_stale(self.stale_run(float("nan")))


if __name__ == "__main__":
    unittest.main()
