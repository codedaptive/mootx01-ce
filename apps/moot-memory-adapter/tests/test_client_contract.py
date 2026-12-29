"""
Client-contract tests for the MOOTx01 Memory Adapter's package surface (SPEC B-2, B-8).

These tests pin which names the package exports with and without the anthropic SDK,
and that SDK dispatch matches direct handler calls. They need no daemon. Every HTTP
call goes to the loopback stub (_CannedDaemon) in _canned_daemon, which records
each POST body and supplies a canned response.

Test classes:
- TestPackageImport (B-8): the import surface with anthropic absent, present,
  and present without its tools submodule.
- TestSdkDispatch (B-8): SDK calls and command objects match handler behaviour.
- TestPackageMetadata: the anthropic extra requires a version with the SDK base class.

Run with `make test-one DIR=apps/moot-memory-adapter` from the worktree root.
"""

import importlib
import os
from pathlib import Path
import re
import sys
import types
import unittest

# Lets the tests import moot_memory from a checkout without installing the package.
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from _contract_constants import _VIEW_PATH
from _daemon_case import _DaemonCase
from _result_reply import _result_reply


# Module names the package import tests take a snapshot of and restore afterwards.
_MANAGED_ROOTS = ("moot_memory", "anthropic")


def _is_managed(name):
    """True for a root module in _MANAGED_ROOTS and for each of its submodules."""
    return any(name == root or name.startswith(root + ".") for root in _MANAGED_ROOTS)


class TestPackageImport(_DaemonCase):
    """B-8: the package's import surface with anthropic absent, present, and partly present.

    Each test imports moot_memory fresh under a simulated anthropic state. setUp
    removes the managed modules from sys.modules and tearDown restores them, so
    no test sees another test's import.
    """

    def setUp(self):
        super().setUp()
        self._saved = {name: mod for name, mod in sys.modules.items() if _is_managed(name)}
        self._drop_managed()

    def tearDown(self):
        self._drop_managed()
        sys.modules.update(self._saved)
        super().tearDown()

    @staticmethod
    def _drop_managed():
        for name in [n for n in sys.modules if _is_managed(n)]:
            del sys.modules[name]

    @staticmethod
    def _import_without_anthropic():
        """Import moot_memory with anthropic blocked.

        A None entry in sys.modules makes `import anthropic` raise ImportError, which
        simulates the SDK being absent even when it is installed.
        """
        sys.modules["anthropic"] = None
        return importlib.import_module("moot_memory")

    def test_without_anthropic_handler_is_exported(self):
        fresh = self._import_without_anthropic()
        self.assertTrue(hasattr(fresh, "MootMemoryHandler"))

    def test_without_anthropic_subclass_is_not_an_attribute(self):
        fresh = self._import_without_anthropic()
        self.assertFalse(hasattr(fresh, "MootMemoryTool"))

    def test_without_anthropic_all_lists_only_handler(self):
        # Guards SPEC B-8: __all__ must not name MootMemoryTool when the SDK import failed,
        # or `from moot_memory import *` raises AttributeError.
        fresh = self._import_without_anthropic()
        self.assertEqual(fresh.__all__, ["MootMemoryHandler"])

    def test_without_anthropic_star_import_succeeds(self):
        # `from moot_memory import *` reads __all__, so a name listed there but not
        # defined raises AttributeError here.
        self._import_without_anthropic()
        namespace = {}
        exec("from moot_memory import *", namespace)
        self.assertIn("MootMemoryHandler", namespace)

    def test_with_anthropic_exports_subclass(self):
        class BetaAbstractMemoryTool:
            """Stand-in for the SDK base class. Only its existence matters to the package."""

        tools = types.ModuleType("anthropic.tools")
        tools.BetaAbstractMemoryTool = BetaAbstractMemoryTool
        anthropic = types.ModuleType("anthropic")
        anthropic.tools = tools
        sys.modules["anthropic"] = anthropic
        sys.modules["anthropic.tools"] = tools

        fresh = importlib.import_module("moot_memory")
        self.assertTrue(hasattr(fresh, "MootMemoryTool"))
        self.assertTrue(issubclass(fresh.MootMemoryTool, BetaAbstractMemoryTool))
        self.assertIn("MootMemoryTool", fresh.__all__)

    def test_with_anthropic_subclass_str_replace_omits_absent_new_str(self):
        # The subclass's new_str defaults to None. An omitted new_str must not reach the
        # wire as "", which would be a value the caller never chose (B-2).
        class BetaAbstractMemoryTool:
            """Stand-in for the SDK base class. Only its existence matters to the package."""

        tools = types.ModuleType("anthropic.tools")
        tools.BetaAbstractMemoryTool = BetaAbstractMemoryTool
        anthropic = types.ModuleType("anthropic")
        anthropic.tools = tools
        sys.modules["anthropic"] = anthropic
        sys.modules["anthropic.tools"] = tools

        fresh = importlib.import_module("moot_memory")
        tool = fresh.MootMemoryTool(base_url=self.base_url)
        tool.str_replace(_VIEW_PATH, "a")
        self.assertEqual(
            self._sent_arguments(),
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "a"})

    def test_sdk_without_tools_submodule_makes_module_import_raise(self):
        # The SDK module imports but its tools submodule is blocked (None in sys.modules).
        # Importing moot_memory.moot_memory must raise ImportError rather than
        # silently skipping the subclass.
        sys.modules["anthropic"] = types.ModuleType("anthropic")
        sys.modules["anthropic.tools"] = None
        with self.assertRaises(ImportError):
            importlib.import_module("moot_memory.moot_memory")


class TestSdkDispatch(_DaemonCase):
    """B-8: SDK dispatch and direct handler calls have the same observable results."""

    def setUp(self):
        super().setUp()
        self._saved = {name: mod for name, mod in sys.modules.items() if _is_managed(name)}
        TestPackageImport._drop_managed()

        class BetaAbstractMemoryTool:
            """Simplified stand-in for SDK command objects and single-object dispatch."""

            def call(self, input):
                if isinstance(input, dict):
                    input = types.SimpleNamespace(**{"view_range": None, **input})
                return self.execute(input)

            def execute(self, command):
                if command.command not in (
                    "view", "create", "str_replace", "insert", "delete", "rename"
                ):
                    raise NotImplementedError(command.command)
                return getattr(self, command.command)(command)

        tools = types.ModuleType("anthropic.tools")
        tools.BetaAbstractMemoryTool = BetaAbstractMemoryTool
        anthropic = types.ModuleType("anthropic")
        anthropic.tools = tools
        sys.modules["anthropic"] = anthropic
        sys.modules["anthropic.tools"] = tools
        self.tool = importlib.import_module("moot_memory").MootMemoryTool(base_url=self.base_url)

    def tearDown(self):
        TestPackageImport._drop_managed()
        sys.modules.update(self._saved)
        super().tearDown()

    def _invoke(self, method, value):
        try:
            return method(value)
        except (TypeError, AttributeError, NotImplementedError) as exc:
            self.fail(f"SDK dispatch raised {type(exc).__name__}: {exc}")

    def _assert_call_matches_handler(self, input_):
        self.stub.reply = _result_reply("daemon text")
        expected = self.h.execute(input_)
        before = self.stub.requests()
        actual = self._invoke(self.tool.call, input_)
        requests = self.stub.requests()
        self.assertEqual(expected, "daemon text")
        self.assertEqual(actual, expected)
        self.assertEqual(len(before), 1)
        self.assertEqual(len(requests), 2)
        self.assertEqual(requests[1]["method"], "tools/call")
        self.assertEqual(requests[1]["params"], before[0]["params"])

    def test_call_view_matches_handler(self):
        self._assert_call_matches_handler(
            {"command": "view", "path": _VIEW_PATH, "view_range": [1, 3]})

    def test_call_create_matches_handler(self):
        self._assert_call_matches_handler(
            {"command": "create", "path": _VIEW_PATH, "file_text": "new"})

    def test_call_str_replace_matches_handler(self):
        self._assert_call_matches_handler(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "old", "new_str": "new"})

    def test_call_insert_matches_handler(self):
        self._assert_call_matches_handler(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": 0, "insert_text": "new"})

    def test_call_delete_matches_handler(self):
        self._assert_call_matches_handler({"command": "delete", "path": _VIEW_PATH})

    def test_call_rename_matches_handler(self):
        self._assert_call_matches_handler(
            {"command": "rename", "old_path": _VIEW_PATH, "new_path": "/memories/b.md"})

    def _assert_execute_matches_handler(self, input_):
        self.stub.reply = _result_reply("daemon text")
        expected = self.h.execute(input_)
        before = self.stub.requests()
        actual = self._invoke(self.tool.execute, types.SimpleNamespace(**input_))
        requests = self.stub.requests()
        self.assertEqual(expected, "daemon text")
        self.assertEqual(actual, expected)
        self.assertEqual(len(before), 1)
        self.assertEqual(len(requests), 2)
        self.assertEqual(requests[1]["method"], "tools/call")
        self.assertEqual(requests[1]["params"], before[0]["params"])

    def test_execute_create_matches_handler(self):
        self._assert_execute_matches_handler(
            {"command": "create", "path": _VIEW_PATH, "file_text": "new"})

    def test_execute_insert_matches_handler(self):
        self._assert_execute_matches_handler(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": 0, "insert_text": "new"})

    def test_execute_delete_matches_handler(self):
        self._assert_execute_matches_handler({"command": "delete", "path": _VIEW_PATH})

    def test_execute_rename_matches_handler(self):
        self._assert_execute_matches_handler(
            {"command": "rename", "old_path": _VIEW_PATH, "new_path": "/memories/b.md"})

    def test_execute_view_omits_none_view_range(self):
        result = self._invoke(self.tool.execute, types.SimpleNamespace(
            command="view", path=_VIEW_PATH, view_range=None))
        self.assertEqual(result, "ok")
        self.assertEqual(self._sent_arguments(), {"command": "view", "path": _VIEW_PATH})

    def test_execute_str_replace_omits_none_new_str(self):
        result = self._invoke(self.tool.execute, types.SimpleNamespace(
            command="str_replace", path=_VIEW_PATH, old_str="old", new_str=None))
        self.assertEqual(result, "ok")
        self.assertEqual(self._sent_arguments(),
                         {"command": "str_replace", "path": _VIEW_PATH, "old_str": "old"})

    def _assert_call_refused_like_handler(self, input_):
        expected = self.h.execute(input_)
        self.assertTrue(expected.startswith("Error:"), expected)
        actual = self._invoke(self.tool.call, input_)
        self.assertEqual(actual, expected)
        self.assertEqual(self.stub.requests(), [])

    def test_call_non_dict_matches_handler_refusal(self):
        self._assert_call_refused_like_handler(None)

    def test_call_invalid_path_matches_handler_refusal(self):
        self._assert_call_refused_like_handler({"command": "view", "path": "/etc/x"})

    def test_call_explicit_none_matches_handler_refusal(self):
        self._assert_call_refused_like_handler(
            {"command": "view", "path": _VIEW_PATH, "view_range": None})

    def test_call_unknown_command_matches_handler_refusal(self):
        self._assert_call_refused_like_handler({"command": "unknown"})


class TestPackageMetadata(unittest.TestCase):
    """The anthropic extra's floor is at least the first version with the SDK base."""

    def test_anthropic_extra_floor_provides_memory_tool(self):
        text = (Path(__file__).resolve().parent.parent / "pyproject.toml").read_text()
        section = re.search(r"(?ms)^\[project\.optional-dependencies\]\s*\n(.*?)(?=^\[|\Z)", text)
        self.assertIsNotNone(section, "missing project.optional-dependencies section")
        extra = re.search(r'^\s*anthropic\s*=\s*\[\s*["\']anthropic>=(\d+\.\d+\.\d+)["\']',
                          section.group(1), re.MULTILINE)
        self.assertIsNotNone(extra, "missing anthropic extra with a version floor")
        version = tuple(int(part) for part in extra.group(1).split("."))
        self.assertGreaterEqual(
            version, (0, 86, 0),
            "moot_memory imports anthropic.tools.BetaAbstractMemoryTool, first shipped in 0.86.0")


if __name__ == "__main__":
    unittest.main()
