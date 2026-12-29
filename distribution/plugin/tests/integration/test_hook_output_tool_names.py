"""Check catalog membership of tool names actually emitted by the hook.

Precommit-check, precompact without a handoff, unknown-window and competing-entry messages emit no tool names.
"""
import importlib.util
import io
import json
import os
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

_TESTS_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, _TESTS_DIR)
from test_v2_catalog_parity import _extract_moot_tool_names, _load_catalog  # noqa: E402

_HOOKS_PY = os.path.join(_TESTS_DIR, "..", "hooks", "moot_hooks.py")


class TestHookOutputToolNames(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("moot_hooks_output_test", _HOOKS_PY)
        cls.hooks = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.hooks)
        cls.catalogs = {
            "Swift": _load_catalog("swift_tools_list.json"),
            "Rust": _load_catalog("rust_tools_list.json"),
        }

    def assert_output_names_in_catalogs(self, mode, data, tmpdir, case):
        data["session_id"] = "output-names-" + uuid.uuid4().hex
        with patch.dict(os.environ, {
            "XDG_CACHE_HOME": tmpdir,
            "HOME": tmpdir,
            "MOOTX01_CONTEXT_WINDOW": "1000000",
        }), patch.object(self.hooks, "is_daemon_reachable", return_value=True), \
                patch.object(self.hooks, "project_name", return_value="test-project"), \
                patch.object(sys, "argv", ["moot_hooks.py", mode]), \
                patch.object(sys, "stdin", io.StringIO(json.dumps(data))), \
                patch.object(sys, "stdout", new_callable=io.StringIO) as stdout:
            with self.assertRaises(SystemExit) as exited:
                self.hooks.main()
        self.assertEqual(exited.exception.code, 0, f"{mode} {case} did not exit cleanly")
        output = stdout.getvalue()
        names = _extract_moot_tool_names(output)
        self.assertTrue(names, f"{mode} {case} emitted no tool names: {output!r}")
        for name in names:
            for port, catalog in self.catalogs.items():
                with self.subTest(mode=mode, case=case, name=name, port=port):
                    self.assertTrue(name in catalog, f"{mode} {case}: {name} is absent from the {port} catalog")
        return output

    def test_context_rungs_emit_catalog_tool_names(self):
        for rung in (30, 50, 70, 85):
            with self.subTest(rung=rung), tempfile.TemporaryDirectory() as tmpdir:
                path = os.path.join(tmpdir, "transcript.jsonl")
                with open(path, "w", encoding="utf-8") as transcript:
                    transcript.write(json.dumps({
                        "isSidechain": False,
                        "message": {
                            "model": "test-model",
                            "usage": {
                                "input_tokens": rung * 10000 - 1,
                                "cache_read_input_tokens": 0,
                                "cache_creation_input_tokens": 0,
                                "output_tokens": 1,
                            },
                        },
                    }) + "\n")
                output = self.assert_output_names_in_catalogs(
                    "context", {"transcript_path": path}, tmpdir, f"rung {rung}")
                self.assertIn(f"about {rung}% full", output)

    def test_session_startup_emits_catalog_tool_names(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            self.assert_output_names_in_catalogs("session", {"source": "startup"}, tmpdir, "startup")

    def test_session_compact_emits_catalog_tool_names(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            self.assert_output_names_in_catalogs("session", {"source": "compact"}, tmpdir, "compact")

    def test_stop_emits_catalog_tool_names(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            path = os.path.join(tmpdir, "transcript.jsonl")
            with open(path, "w", encoding="utf-8") as transcript:
                transcript.write(json.dumps({"message": {"content": [{
                    "type": "tool_use",
                    "name": "mcp__plugin_mootx01_memory__moot_memory_search",
                    "input": {"query": "example"},
                }]}}) + "\n")
            self.assert_output_names_in_catalogs("stop", {"transcript_path": path}, tmpdir, "no writeback")

    def test_plan_approved_emits_catalog_tool_names(self):
        with tempfile.TemporaryDirectory() as tmpdir:
            self.assert_output_names_in_catalogs(
                "plan-approved", {"tool_response": {"plan": "# Example plan\nDo the work."}},
                tmpdir, "approved")
