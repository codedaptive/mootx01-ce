"""MootMemoryHandler: runs memory_20250818 commands through the daemon's MCP HTTP transport.

Over 150 lines on purpose: the handler is one class whose private methods call each other,
and going below the limit would take mixins or turning _validate, _mcp and the command
methods into module functions in place of methods.
"""

import http.client
import json
import urllib.request
from typing import Any

from ._line_value import _line_value
from ._reply_text import _reply_text
from ._size_refusal import _size_refusal
from ._str_value import _str_value
from .constants import MEMORIES_ROOT


class MootMemoryHandler:
    """Handles Anthropic memory_20250818 commands via MOOTx01 MCP HTTP."""

    def __init__(self, base_url: str = "http://127.0.0.1:4242"):
        """Bind the handler to the MOOTx01 daemon at base_url."""
        self.base_url = base_url.rstrip("/")

    def execute(self, input_: Any) -> str:
        """Run one memory_20250818 command and return the reply text. Never raises.

        input_ is a dict whose "command" is a str. The client refuses these itself and
        returns text starting "Error:" without sending a request: a non-dict input, a
        non-str command, an unknown command, a refused path, an argument of the wrong
        type, text added by create, str_replace or insert over the size cap, a lone
        surrogate in one of those text arguments, and arguments that cannot be encoded as JSON.
        A transport or decoding failure returns "Error: MCP call failed: ...", and so does
        a reply nested too deeply to display. A server reply returns its text unchanged,
        except that a reply marked isError: true or a JSON-RPC error object starts with
        "Error:" (SPEC B-4, § 6).
        """
        if not isinstance(input_, dict):
            return "Error: input must be an object"
        command = input_.get("command", "")
        if not isinstance(command, str):
            return "Error: command must be a string"
        dispatch = {
            "view": self._view,
            "create": self._create,
            "str_replace": self._str_replace,
            "insert": self._insert,
            "delete": self._delete,
            "rename": self._rename,
        }
        handler = dispatch.get(command)
        if handler is None:
            return f"Error: unknown command {command}"
        try:
            return handler(input_)
        except ValueError as e:
            return f"Error: {e}"

    # ── Commands ─────────────────────────────────────────────────────

    def _view(self, input_: dict) -> str:
        """Send a view. view_range is forwarded unchanged when the caller supplies the key."""
        args: dict[str, Any] = {
            "command": "view", "path": self._validate(input_.get("path", "")),
        }
        if "view_range" in input_:
            view_range = input_["view_range"]
            # memory_view reads a "start,end" string or a two-element array (Swift
            # memoryView, Rust memory_view).
            if not isinstance(view_range, (str, list)):
                raise ValueError("view_range must be a string or a list")
            args["view_range"] = view_range
        return self._mcp("memory", args)

    def _create(self, input_: dict) -> str:
        """Send supplied file_text after preflighting its UTF-8 bytes against MAX_FILE_SIZE."""
        args: dict[str, Any] = {
            "command": "create", "path": self._validate(input_.get("path", "")),
        }
        if "file_text" in input_:
            file_text = _str_value(input_, "file_text")
            refusal = _size_refusal(file_text)
            if refusal is not None:
                return refusal
            args["file_text"] = file_text
        return self._mcp("memory", args)

    def _str_replace(self, input_: dict) -> str:
        """Send supplied old_str and new_str; cap new_str at MAX_FILE_SIZE UTF-8 bytes."""
        args: dict[str, Any] = {
            "command": "str_replace", "path": self._validate(input_.get("path", "")),
        }
        if "old_str" in input_:
            args["old_str"] = _str_value(input_, "old_str")
        if "new_str" in input_:
            new_str = _str_value(input_, "new_str")
            refusal = _size_refusal(new_str)
            if refusal is not None:
                return refusal
            args["new_str"] = new_str
        return self._mcp("memory", args)

    def _insert(self, input_: dict) -> str:
        """Send supplied insert_line and insert_text; cap insert_text at MAX_FILE_SIZE UTF-8 bytes."""
        args: dict[str, Any] = {
            "command": "insert", "path": self._validate(input_.get("path", "")),
        }
        if "insert_line" in input_:
            args["insert_line"] = _line_value(input_, "insert_line")
        if "insert_text" in input_:
            insert_text = _str_value(input_, "insert_text")
            refusal = _size_refusal(insert_text)
            if refusal is not None:
                return refusal
            args["insert_text"] = insert_text
        return self._mcp("memory", args)

    def _delete(self, input_: dict) -> str:
        """Send a delete for the validated path."""
        path = self._validate(input_.get("path", ""))
        return self._mcp("memory", {"command": "delete", "path": path})

    def _rename(self, input_: dict) -> str:
        """Send a rename. Both old_path and new_path are validated."""
        old = self._validate(input_.get("old_path", ""))
        new = self._validate(input_.get("new_path", ""))
        return self._mcp("memory", {
            "command": "rename", "old_path": old, "new_path": new
        })

    # ── Path validation ──────────────────────────────────────────────

    def _validate(self, path: Any) -> str:
        """Return path when the client accepts it as a /memories path; raise ValueError otherwise.

        Checks run in this order: type, empty, encoded separators, "..", the
        /memories prefix on a segment boundary, and dot-prefixed segments.
        """
        if not isinstance(path, str):
            # repr recurses through the nesting, so a value nested past the limit is shown as
            # a placeholder. A non-string path is still refused, and execute still returns text.
            try:
                shown = repr(path)
            except RecursionError:
                shown = "<nested too deeply to display>"
            raise ValueError(f"Path must be a string: {shown}")
        if not path:
            raise ValueError("Empty path")
        # %2e and %2f are refused in any letter case. Both servers refuse these encodings
        # too (MemoryToolAdapter.swift validateMemPath, memory_adapter.rs validate_path),
        # so this is a second layer for encoded traversal, not the only one.
        lowered = path.lower()
        if "%2e" in lowered or "%2f" in lowered:
            raise ValueError(f"URL-encoded traversal: {path}")
        # ".." is a plain substring test, so it also refuses names such as "a..b". The
        # servers use the same substring test (validateMemPath, validate_path).
        if ".." in path:
            raise ValueError(f"Path traversal: {path}")
        # Enforce a path-SEGMENT boundary, not a bare string prefix: a plain
        # startswith("/memories") also accepts siblings like "/memories2/x" or
        # "/memoriesxvictim.txt", which would forward outside the intended tree.
        # Both servers enforce the same segment boundary (SPEC SRV-1), so this check is
        # defense in depth in front of them.
        if path != MEMORIES_ROOT and not path.startswith(MEMORIES_ROOT + "/"):
            raise ValueError(f"Must be {MEMORIES_ROOT} or start with {MEMORIES_ROOT}/: {path}")
        # Both servers reject dot-prefixed segments (SPEC SRV-1), including on direct MCP
        # calls. This client check is defense in depth.
        if any(part.startswith(".") for part in path.split("/") if part):
            raise ValueError(f"Hidden path components not allowed: {path}")
        return path

    # ── MCP HTTP transport ───────────────────────────────────────────

    def _mcp(self, tool: str, args: dict) -> str:
        """POST one tools/call for tool with args and return the text of the reply.

        Arguments that cannot be encoded as JSON are refused before any request is
        sent. A connection, timeout, HTTP or decoding failure, including a body nested
        too deeply to decode, returns text starting "Error: MCP call failed: ".
        """
        try:
            payload = json.dumps({
                "jsonrpc": "2.0", "id": 1,
                "method": "tools/call",
                "params": {"name": tool, "arguments": args},
            }).encode()
        except (TypeError, ValueError, RecursionError) as e:
            # Serialisation is the one place an arbitrary caller value can fail: a view_range
            # list holding an object, or a list nested past the encoder's depth limit. So it
            # is caught here only.
            return f"Error: arguments cannot be encoded as JSON: {e}"
        req = urllib.request.Request(
            self.base_url, data=payload,
            # Loopback Origin: the daemon's HTTP transport refuses non-loopback
            # Origins (HTTPServer.swift isOriginAllowed, http_server.rs
            # is_origin_allowed). 30 s caps a stalled daemon call.
            headers={"Content-Type": "application/json", "Origin": "http://127.0.0.1"},
            method="POST",
        )
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                body = json.loads(resp.read())
        except (OSError, http.client.HTTPException, ValueError, RecursionError) as e:
            # OSError covers refused connections, timeouts and HTTP error statuses.
            # HTTPException covers a reply that is dropped or cut short. ValueError covers
            # a body that is not valid JSON. RecursionError covers a body nested past the
            # decoder's depth limit, if the interpreter enforces one.
            return f"Error: MCP call failed: {e}"
        return _reply_text(body)
