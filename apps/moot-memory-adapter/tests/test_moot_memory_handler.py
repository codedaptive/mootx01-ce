"""
Client-contract tests for MootMemoryHandler.execute (SPEC B-2, I-3).

They need no daemon. Every HTTP call goes to the loopback stub (_CannedDaemon) in
_canned_daemon, which records each POST body, so a test can assert exactly what
the client sent.

Test classes:
- TestArgumentForwarding (B-2): one tools/call carries the command, the path(s)
  and only the optional keys the caller supplied, with values unchanged.
- TestRefusedWithoutRequest (I-3): input the client cannot send never raises. It returns
  text starting "Error:" and sends no HTTP request. The refused input covers wrong types,
  content over the size cap (counted in UTF-8 bytes) and lone surrogates.

Run with `make test-one DIR=apps/moot-memory-adapter` from the worktree root.
"""

import json
import os
import sys
import unittest
from unittest import mock

# Puts the package root on sys.path so moot_memory, which _daemon_case imports,
# loads from a checkout without installing the package.
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from _call_on_small_stack import _call_on_small_stack
from _contract_constants import _CAP_TEXT, _VIEW_PATH
from _daemon_case import _DaemonCase
from _deep_list import _deep_list


class TestArgumentForwarding(_DaemonCase):
    """B-2: the client forwards what the caller supplied, unchanged, and nothing it invented."""

    def test_view_range_string_is_forwarded_as_given(self):
        args = self._forwarded_arguments(
            {"command": "view", "path": _VIEW_PATH, "view_range": "1,3"})
        self.assertEqual(args, {"command": "view", "path": _VIEW_PATH, "view_range": "1,3"})

    def test_view_range_list_is_forwarded_as_given(self):
        args = self._forwarded_arguments(
            {"command": "view", "path": _VIEW_PATH, "view_range": [1, 3]})
        self.assertEqual(args, {"command": "view", "path": _VIEW_PATH, "view_range": [1, 3]})

    def test_view_without_view_range_omits_the_key(self):
        args = self._forwarded_arguments({"command": "view", "path": _VIEW_PATH})
        self.assertEqual(args, {"command": "view", "path": _VIEW_PATH})

    def test_create_without_file_text_omits_the_key(self):
        # No "" default: an omitted file_text stays omitted, so the server's own refusal applies.
        args = self._forwarded_arguments({"command": "create", "path": _VIEW_PATH})
        self.assertEqual(args, {"command": "create", "path": _VIEW_PATH})

    def test_str_replace_without_old_str_omits_the_key(self):
        args = self._forwarded_arguments(
            {"command": "str_replace", "path": _VIEW_PATH, "new_str": "x"})
        self.assertEqual(args, {"command": "str_replace", "path": _VIEW_PATH, "new_str": "x"})

    def test_str_replace_without_new_str_omits_the_key(self):
        args = self._forwarded_arguments(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "x"})
        self.assertEqual(args, {"command": "str_replace", "path": _VIEW_PATH, "old_str": "x"})

    def test_insert_without_insert_line_omits_the_key(self):
        # No 0 default: an omitted insert_line must not become "prepend at line 0".
        args = self._forwarded_arguments(
            {"command": "insert", "path": _VIEW_PATH, "insert_text": "t"})
        self.assertEqual(args, {"command": "insert", "path": _VIEW_PATH, "insert_text": "t"})

    def test_insert_without_insert_text_omits_the_key(self):
        args = self._forwarded_arguments(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": 1})
        self.assertEqual(args, {"command": "insert", "path": _VIEW_PATH, "insert_line": 1})

    # The cap is inclusive: content of exactly MAX_FILE_SIZE bytes is sent. These tests guard
    # the boundary against an off-by-one that would refuse content at the cap.

    def test_str_replace_new_str_at_cap_forwarded(self):
        new_str = "x" * 102400
        args = self._forwarded_arguments(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "a", "new_str": new_str})
        self.assertEqual(args["new_str"], new_str)

    def test_insert_insert_text_at_cap_forwarded(self):
        insert_text = "x" * 102400
        args = self._forwarded_arguments(
            {"command": "insert", "path": _VIEW_PATH,
             "insert_line": 0, "insert_text": insert_text})
        self.assertEqual(args["insert_text"], insert_text)


class TestRefusedWithoutRequest(_DaemonCase):
    """I-3: input the client refuses never raises. It returns "Error:" text and sends nothing."""

    def _assert_refused_locally(self, input_, small_stack=False):
        """Assert no request and return "Error:" text; small_stack=True uses a 6 MiB stack."""
        try:
            if small_stack:
                result = _call_on_small_stack(self.h.execute, input_)
            else:
                result = self.h.execute(input_)
        except Exception as exc:
            self.fail(f"execute raised {type(exc).__name__}: {exc} (I-3: must never raise)")
        self.assertEqual(self.stub.requests(), [],
                         "the client must refuse before sending any HTTP request")
        self.assertIsInstance(result, str)
        self.assertTrue(result.startswith("Error:"), f"expected 'Error:' text, got {result!r}")
        return result

    def test_none_input_returns_error_without_request(self):
        self._assert_refused_locally(None)

    def test_string_input_returns_error_without_request(self):
        self._assert_refused_locally("view")

    def test_list_command_returns_error_without_request(self):
        self._assert_refused_locally({"command": ["view"], "path": "/memories"})

    def test_non_string_path_returns_error_without_request(self):
        self._assert_refused_locally({"command": "view", "path": 42})

    def test_deeply_nested_non_string_path_returns_error_without_request(self):
        # The refusal message shows the value with repr, which recurses past the limit for
        # this path. The refusal must still be text (I-3).
        self._assert_refused_locally({"command": "view", "path": _deep_list()}, small_stack=True)

    def test_create_file_text_none_returns_error_without_request(self):
        self._assert_refused_locally(
            {"command": "create", "path": _VIEW_PATH, "file_text": None})

    def test_insert_bytes_insert_line_returns_error_without_request(self):
        self._assert_refused_locally(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": b"x", "insert_text": "t"})

    def test_insert_bool_insert_line_returns_error_without_request(self):
        # bool is a subclass of int, so an isinstance(int) check alone would let True through.
        # On the wire it would be JSON true, not a line number.
        self._assert_refused_locally(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": True, "insert_text": "t"})

    def test_str_replace_int_old_str_returns_error_without_request(self):
        self._assert_refused_locally(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": 5, "new_str": "x"})

    def test_rename_int_new_path_returns_error_without_request(self):
        # old_path is valid, so the refusal under test is the new_path type, not an empty path.
        self._assert_refused_locally(
            {"command": "rename", "old_path": _VIEW_PATH, "new_path": 7})

    def test_view_object_view_range_returns_error_without_request(self):
        self._assert_refused_locally(
            {"command": "view", "path": _VIEW_PATH, "view_range": object()})

    def test_view_range_list_holding_object_returns_encoding_error_without_request(self):
        # The list passes the type check in _view. json.dumps refuses the object in _mcp.
        result = self.h.execute(
            {"command": "view", "path": _VIEW_PATH, "view_range": [object()]})
        self.assertTrue(result.startswith("Error: arguments cannot be encoded as JSON"), result)
        self.assertEqual(self.stub.requests(), [],
                         "the client must refuse before sending any HTTP request")

    def test_view_range_encoder_recursion_returns_encoding_error_without_request(self):
        # json.dumps raises RecursionError on deep lists on 3.11/3.12, but 3.14/3.15
        # encode a 100,000-deep list. Simulate the failure to exercise it on both.
        # It must come back as text, not a raise, and nothing may be sent (I-3).
        with mock.patch.object(json, "dumps", side_effect=RecursionError("encoder depth")):
            result = self.h.execute(
                {"command": "view", "path": _VIEW_PATH, "view_range": [1]})
        self.assertTrue(result.startswith("Error: arguments cannot be encoded as JSON"), result)
        self.assertEqual(self.stub.requests(), [],
                         "the client must refuse before sending any HTTP request")

    # Content over MAX_FILE_SIZE (102400 bytes) is refused before any request is sent, as
    # create already does. The size is counted in UTF-8 bytes, not characters.

    def test_str_replace_new_str_over_cap_refused(self):
        result = self._assert_refused_locally(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "a",
             "new_str": "x" * 102401})
        self.assertEqual(result, _CAP_TEXT)

    def test_insert_insert_text_over_cap_refused(self):
        result = self._assert_refused_locally(
            {"command": "insert", "path": _VIEW_PATH,
             "insert_line": 0, "insert_text": "x" * 102401})
        self.assertEqual(result, _CAP_TEXT)

    def test_str_replace_multibyte_over_cap_in_bytes_refused(self):
        # U+00E9 is two UTF-8 bytes. 51,201 of them are 102,402 bytes, which is over the cap,
        # yet the character count is under it. A character count would wrongly let this through.
        new_str = "é" * 51201
        self.assertLess(len(new_str), 102400)
        result = self._assert_refused_locally(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "a", "new_str": new_str})
        self.assertEqual(result, _CAP_TEXT)

    def test_insert_multibyte_over_cap_in_bytes_refused(self):
        # Same byte-counting case as the str_replace test above, for insert_text.
        insert_text = "é" * 51201
        self.assertLess(len(insert_text), 102400)
        result = self._assert_refused_locally(
            {"command": "insert", "path": _VIEW_PATH,
             "insert_line": 0, "insert_text": insert_text})
        self.assertEqual(result, _CAP_TEXT)

    # A lone surrogate has no UTF-8 encoding. json.dumps would escape it and send the request,
    # so the client refuses it first. The text is the one the strict encode error produces.

    def test_create_lone_surrogate_refused(self):
        result = self._assert_refused_locally(
            {"command": "create", "path": _VIEW_PATH, "file_text": "\ud800"})
        self.assertTrue(result.startswith("Error: 'utf-8' codec can't encode"), result)

    def test_str_replace_lone_surrogate_refused(self):
        result = self._assert_refused_locally(
            {"command": "str_replace", "path": _VIEW_PATH, "old_str": "a", "new_str": "\ud800"})
        self.assertTrue(result.startswith("Error: 'utf-8' codec can't encode"), result)

    def test_insert_lone_surrogate_refused(self):
        result = self._assert_refused_locally(
            {"command": "insert", "path": _VIEW_PATH, "insert_line": 0, "insert_text": "\ud800"})
        self.assertTrue(result.startswith("Error: 'utf-8' codec can't encode"), result)


if __name__ == "__main__":
    unittest.main()
