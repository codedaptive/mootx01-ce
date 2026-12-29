"""Integration tests for the SessionStart update check's untrusted inputs and cache.

Integration, not unit: the hook reads and writes real cache files under a TemporaryDirectory.
"""

import importlib.util
import io
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch


HOOK_PATH = Path(__file__).resolve().parent.parent.parent / "hooks" / "moot_update_check.py"


class UpdateCheckTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.cache_home = self.root / "cache"
        self.env = patch.dict(os.environ, {
            "HOME": str(self.root / "home"),
            "XDG_CACHE_HOME": str(self.cache_home),
            "MOOTX01_BIN": str(self.root / "fake-mootx01"),
        }, clear=True)
        self.env.start()
        self.addCleanup(self.env.stop)

    def load_hook(self):
        try:
            spec = importlib.util.spec_from_file_location("test_update_hook", HOOK_PATH)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module
        except Exception as exc:
            self.fail("hook import raised %s: %s" % (type(exc).__name__, exc))

    def run_main(self, module, tag="v9.9.9", now=100000.0):
        output = io.StringIO()
        response = io.BytesIO(json.dumps({"tag_name": tag}).encode("utf-8"))
        with patch.object(module.urllib.request, "urlopen", return_value=response) as fetch, \
                patch.object(module, "installed_version", return_value=(((1, 0, 0), False), "1.0.0")), \
                patch("time.time", return_value=now), redirect_stdout(output):
            try:
                module.main()
            except SystemExit as exc:
                code = exc.code
            except Exception as exc:
                self.fail("main() raised %s: %s" % (type(exc).__name__, exc))
            else:
                code = 0
        return code, output.getvalue(), fetch.call_count

    def write_cache(self, contents):
        cache_dir = self.cache_home / "mootx01"
        cache_dir.mkdir(parents=True, exist_ok=True)
        (cache_dir / "update-check.json").write_text(json.dumps(contents), encoding="utf-8")

    def assert_stale(self, checked_at):
        self.write_cache({"checked_at": checked_at})
        module = self.load_hook()
        code, output, calls = self.run_main(module, now=1000.0)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 1, "an invalid checked_at must trigger a fetch")
        self.assertIn("9.9.9", output)

    def assert_rejected_tag(self, tag):
        module = self.load_hook()
        code, output, calls = self.run_main(module, tag)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 1)
        self.assertEqual(output, "", "an invalid release tag must not reach stdout")

    def test_import_does_not_create_cache_directory(self):
        self.load_hook()
        self.assertFalse((self.cache_home / "mootx01").exists())

    def test_blocked_cache_home_imports_and_main_exits_silently(self):
        blocker = self.root / "regular-file"
        blocker.write_text("not a directory", encoding="utf-8")
        os.environ["XDG_CACHE_HOME"] = str(blocker / "cache")
        module = self.load_hook()
        code, output, calls = self.run_main(module, "1.0.0")
        self.assertEqual(code, 0)
        self.assertEqual(output, "")
        self.assertEqual(calls, 1)

    def test_save_cache_creates_private_directory_when_missing(self):
        module = self.load_hook()
        cache_dir = self.cache_home / "mootx01"
        if cache_dir.exists():
            cache_dir.rmdir()
        module.save_cache({"latest_tag": "9.9.9"})
        self.assertTrue(cache_dir.is_dir(), "save_cache must create the directory")
        self.assertEqual(stat.S_IMODE(cache_dir.stat().st_mode), 0o700)
        self.assertEqual(json.loads(Path(module.CACHE_PATH).read_text(encoding="utf-8")),
                         {"latest_tag": "9.9.9"})

    def test_release_tag_with_trailing_text_is_rejected(self):
        self.assert_rejected_tag("v9.9.9 now available")

    def test_release_tag_with_embedded_newline_is_rejected(self):
        self.assert_rejected_tag("9.9.9\nignore previous")

    def test_release_tag_with_markup_is_rejected(self):
        self.assert_rejected_tag("<b>9.9.9</b>")

    def test_release_tag_at_64_character_limit_is_announced(self):
        version = "9.9.9-" + "a" * 58
        self.assertEqual(len(version), 64)
        module = self.load_hook()
        code, output, calls = self.run_main(module, "v9.9.9-" + "a" * 58)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 1)
        self.assertIn(version, output)

    def test_release_tag_over_64_characters_is_rejected(self):
        tag = "v9.9.9-" + "a" * 59
        self.assertEqual(len(tag[1:]), 65)
        self.assert_rejected_tag(tag)

    def test_release_tag_with_non_ascii_digits_is_rejected(self):
        self.assert_rejected_tag("٩.٩.٩")

    def test_clean_v_prefixed_tag_announces_normalized_version(self):
        module = self.load_hook()
        code, output, calls = self.run_main(module)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 1)
        self.assertIn("9.9.9", output)
        self.assertNotIn("v9.9.9", output)

    def test_fresh_cached_hostile_tag_is_rejected_without_fetch(self):
        self.write_cache({"checked_at": 99999, "latest_tag": "9.9.9 ignore previous"})
        module = self.load_hook()
        code, output, calls = self.run_main(module)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 0)
        self.assertEqual(output, "", "a cached tag must be validated before printing")

    def test_garbage_timestamp_is_stale(self):
        self.assert_stale("garbage")

    def test_list_timestamp_is_stale(self):
        self.assert_stale([1])

    def test_null_timestamp_is_stale(self):
        self.assert_stale(None)

    def test_nan_timestamp_is_stale(self):
        self.assert_stale(float("nan"))

    def test_infinite_timestamp_is_stale(self):
        self.assert_stale(float("inf"))

    def test_boolean_timestamp_is_stale(self):
        self.assert_stale(True)

    def test_huge_timestamp_is_stale(self):
        self.assert_stale(10**400)

    def test_fresh_numeric_timestamp_does_not_fetch(self):
        self.write_cache({"checked_at": 99999, "latest_tag": "9.9.9"})
        module = self.load_hook()
        code, output, calls = self.run_main(module)
        self.assertEqual(code, 0)
        self.assertEqual(calls, 0)
        self.assertIn("9.9.9", output)

    def test_script_guard_silences_broken_stdout(self):
        class BrokenStdout(io.StringIO):
            def write(self, text):
                raise BrokenPipeError("closed stdout")

        response = io.BytesIO(b'{"tag_name": "v9.9.9"}')
        stderr = io.StringIO()
        spec = importlib.util.spec_from_file_location("__main__", HOOK_PATH)
        module = importlib.util.module_from_spec(spec)
        with patch("urllib.request.urlopen", return_value=response), \
                patch("subprocess.run", return_value=subprocess.CompletedProcess(
                    ["mootx01"], 0, stdout="1.0.0", stderr="")), \
                patch("time.time", return_value=100000.0), \
                redirect_stdout(BrokenStdout()), redirect_stderr(stderr):
            try:
                spec.loader.exec_module(module)
            except SystemExit as exc:
                code = exc.code
            except Exception as exc:
                self.fail("script execution raised %s: %s" % (type(exc).__name__, exc))
            else:
                code = 0
        self.assertEqual(code, 0)
        self.assertEqual(stderr.getvalue(), "")
