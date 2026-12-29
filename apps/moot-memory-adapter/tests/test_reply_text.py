"""
Client-contract tests for the text a server failure comes back as (SPEC B-4, I-3, § 6).

They need no daemon. Every HTTP call goes to the loopback stub (_CannedDaemon) in
_canned_daemon, which supplies a canned response. Some tests patch the JSON decoder
to exercise handling of decoded objects or decoder errors.

Test classes:
- TestServerFailureText (B-4, § 6): server failures come back as text starting
  "Error:"; an existing prefix is not added again. A JSON-RPC error message is
  returned without the whole reply's dict repr. A reply too deeply nested to
  read also comes back as text (I-3).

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
from _contract_constants import _VIEW_PATH
from _daemon_case import _DaemonCase
from _deep_json import _deep_json
from _deep_list import _deep_list
from _result_reply import _result_reply


class TestServerFailureText(_DaemonCase):
    """B-4 and § 6: server failures return text; an existing "Error:" prefix is not added again."""

    def _view(self):
        return {"command": "view", "path": _VIEW_PATH}

    def test_jsonrpc_error_object_becomes_error_text(self):
        self.stub.reply = {
            "jsonrpc": "2.0", "id": 1,
            "error": {"code": -32602, "message": "bad params"},
        }
        result = self.h.execute(self._view())
        self.assertTrue(result.startswith("Error:"), result)
        # A dict repr would carry the braces of the whole JSON-RPC body.
        self.assertNotIn("{", result)
        self.assertEqual(result, "Error: bad params")

    def test_is_error_result_gets_error_prefix(self):
        self.stub.reply = _result_reply("nope", is_error=True)
        self.assertEqual(self.h.execute(self._view()), "Error: nope")

    def test_is_error_text_already_prefixed_is_not_doubled(self):
        # The client adds the prefix only when the server text lacks it.
        self.stub.reply = _result_reply("Error: already", is_error=True)
        self.assertEqual(self.h.execute(self._view()), "Error: already")

    def test_non_error_result_text_passes_through_unchanged(self):
        self.stub.reply = _result_reply("fine", is_error=False)
        self.assertEqual(self.h.execute(self._view()), "fine")

    def test_reply_that_is_not_an_object_returns_error_text(self):
        # Valid JSON that is not an object gets the non-object text (INTERFACE § 3.3).
        self.stub.reply = [1]
        self.assertEqual(self.h.execute(self._view()),
                         "Error: MCP call failed: reply is not a JSON object: [1]")

    def test_reply_nested_too_deeply_returns_error_text(self):
        # On 3.14/3.15 the decoder builds the body, but rendering the whole reply's
        # repr raises. On 3.11/3.12 the decoder raises first; either fallback must
        # return text starting "Error:" (I-3).
        self.stub.reply = b'{"result": ' + _deep_json() + b"}"
        self._assert_error_text(self._view(), small_stack=True)

    def test_reply_text_too_deep_to_render_returns_error_text(self):
        # json.loads is replaced so the reply reaches the text rendering as a Python object
        # nested past the recursion limit of repr. Rendering the text then raises, and the
        # caller must still get text (I-3).
        with mock.patch.object(json, "loads", return_value={"result": _deep_list()}):
            self._assert_error_text(self._view(), small_stack=True)

    def test_deeply_nested_non_object_reply_returns_error_text(self):
        # A bare deep array is valid JSON but not an object, so the non-object text would
        # render its repr. The rendering must fall back to text, not raise (I-3). On
        # 3.11/3.12 the decoder raises first; its fallback also starts "Error:".
        self.stub.reply = _deep_json()
        self._assert_error_text(self._view(), small_stack=True)

    def test_deeply_nested_error_object_returns_error_text(self):
        # The error member is a list, not a dict, so its message is taken from str(error).
        # That str() recurses past the limit and must fall back to text (I-3). On
        # 3.11/3.12 the decoder raises first; its fallback also starts "Error:".
        self.stub.reply = b'{"error": ' + _deep_json() + b"}"
        self._assert_error_text(self._view(), small_stack=True)

    def test_deep_extra_key_beside_valid_text_still_returns_the_text(self):
        # Decoder depth limits belong to the interpreter: 3.11/3.12 cannot decode
        # this depth, so a wire body would test the decoder rather than rendering.
        # The client returns the text without rendering the deep sibling (SPEC B-4).
        with mock.patch.object(json, "loads", return_value={
            "result": {"content": [{"type": "text", "text": "ok"}]},
            "extra": _deep_list(),
        }):
            result = _call_on_small_stack(self.h.execute, self._view())
        self.assertEqual(result, "ok")
        self.assertIsInstance(result, str)

    def test_decoder_recursion_error_returns_mcp_failure_text(self):
        # Some interpreters raise RecursionError from the decoder itself. The body never
        # reaches the rendering, so the caller gets the transport failure text (I-3).
        with mock.patch.object(json, "loads", side_effect=RecursionError("decoder depth")):
            result = self._assert_error_text(self._view())
        self.assertTrue(result.startswith("Error: MCP call failed: "), result)

    def _assert_error_text(self, input_, small_stack=False):
        """Assert execute returns "Error:" str text; small_stack=True uses a 6 MiB stack."""
        try:
            if small_stack:
                result = _call_on_small_stack(self.h.execute, input_)
            else:
                result = self.h.execute(input_)
        except RecursionError as exc:
            self.fail(f"execute raised RecursionError: {exc} (I-3: must never raise)")
        self.assertIsInstance(result, str)
        self.assertTrue(result.startswith("Error:"), f"expected 'Error:' text, got {result!r}")
        return result


if __name__ == "__main__":
    unittest.main()
