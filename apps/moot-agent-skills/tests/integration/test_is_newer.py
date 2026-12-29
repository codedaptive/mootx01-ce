"""Tests for hooks-src/is_newer.py, through the update check hook.

Behaviour covered:
  equal versions are silent, and a stable release beats a matching prerelease.

The hook runs as a subprocess with a clean environment (UpdateCheckCase).

Run with: make test-one DIR=apps/moot-agent-skills GROUP=integration
"""

import unittest

from _update_check_case import UpdateCheckCase


class TestVersionCompare(UpdateCheckCase):
    """equal versions are silent and a stable release beats its prerelease."""

    def test_equal_remote_version_is_silent(self):
        result = self.run_hook(self.release_url({"tag_name": "1.0.0"}))
        self.assert_silent_success(result)

    def test_stable_release_is_newer_than_installed_prerelease_of_same_core(self):
        self.binary = self.fake_binary("1.0.0-beta")
        result = self.run_hook(self.release_url({"tag_name": "1.0.0"}))
        self.assertIn("1.0.0", result.stdout)
        self.assertIn("installed: 1.0.0-beta", result.stdout)


if __name__ == "__main__":
    unittest.main()
