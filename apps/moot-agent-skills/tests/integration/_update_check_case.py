"""Shared setup for the update check tests: the hook path, a fresh module load,
and the UpdateCheckCase base class. It holds no test methods.
"""

import importlib.util
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest
import uuid

# The hook from MOOT_HOOKS_DIR (the shipped hooks) when set, else from hooks-src.
HOOK_PATH = os.path.abspath(os.path.join(
    os.environ.get("MOOT_HOOKS_DIR")
    or os.path.join(os.path.dirname(__file__), "..", "..", "hooks-src"),
    "moot_update_check.py"))


def load_hook_module():
    """Load the hook under a fresh module name so module-level code runs again."""
    name = "moot_update_check_%s" % uuid.uuid4().hex
    spec = importlib.util.spec_from_file_location(name, HOOK_PATH)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class UpdateCheckCase(unittest.TestCase):
    """A private temp root holding a cache home, a home dir and a fake mootx01."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="moot-update-check-")
        self.addCleanup(shutil.rmtree, self.root, True)
        self.cache_home = os.path.join(self.root, "cache")
        self.home = os.path.join(self.root, "home")
        os.makedirs(self.cache_home)
        os.makedirs(self.home)
        self.binary = self.fake_binary("1.0.0")

    def fake_binary(self, *lines):
        """Write an executable `mootx01` whose output for any args is `lines`."""
        bin_dir = os.path.join(self.root, "bin-%s" % uuid.uuid4().hex)
        os.makedirs(bin_dir)
        path = os.path.join(bin_dir, "mootx01")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("#!/bin/sh\n")
            for line in lines:
                fh.write("echo %s\n" % shlex.quote(line))
        os.chmod(path, 0o755)
        return path

    def release_url(self, payload):
        """file:// URL of `payload` (a dict) written as the release-info JSON."""
        path = os.path.join(self.root, "release-%s.json" % uuid.uuid4().hex)
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(payload, fh)
        return "file://" + path

    def write_cache(self, payload):
        """Write the hook's update-check.json under the private cache home."""
        cache_dir = os.path.join(self.cache_home, "mootx01")
        os.makedirs(cache_dir, exist_ok=True)
        with open(os.path.join(cache_dir, "update-check.json"), "w", encoding="utf-8") as fh:
            json.dump(payload, fh)

    def run_hook(self, url, force=True, extra_env=None):
        """Run the hook as a script with a clean environment plus the overrides.

        The environment is built from scratch; extra_env can set opt-out or
        override other values. MOOTX01_FORCE_UPDATE_CHECK bypasses the 24h
        throttle and is set when `force` is true unless overridden.
        """
        env = {
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "HOME": self.home,
            "XDG_CACHE_HOME": self.cache_home,
            "MOOTX01_BIN": self.binary,
            "MOOTX01_UPDATE_URL": url,
        }
        if force:
            env["MOOTX01_FORCE_UPDATE_CHECK"] = "1"
        env.update(extra_env or {})
        return subprocess.run([sys.executable, HOOK_PATH], env=env,
                              capture_output=True, text=True, timeout=60)

    def assert_silent_success(self, result):
        """A discarded tag: exit 0 and nothing at all on stdout."""
        self.assertEqual(result.returncode, 0, "stderr:\n" + result.stderr)
        self.assertEqual(result.stdout, "", "a discarded tag must print nothing")
