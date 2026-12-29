"""MootMemoryTool: the Anthropic SDK subclass backed by MootMemoryHandler.

This module imports only when the SDK provides anthropic.tools. The facade
(moot_memory.moot_memory) decides whether to import it.
"""

from typing import Any, Optional

from anthropic.tools import BetaAbstractMemoryTool

from .moot_memory_handler import MootMemoryHandler


class MootMemoryTool(BetaAbstractMemoryTool):
    """Drop-in replacement for BetaLocalFilesystemMemoryTool backed by MOOTx01.

    call accepts raw runner input; execute accepts an SDK command object.
    Both delegate to the handler instead of dispatching to keyword methods.
    """

    def __init__(self, base_url: str = "http://127.0.0.1:4242"):
        """Bind the tool to the MOOTx01 daemon at base_url."""
        self._handler = MootMemoryHandler(base_url=base_url)

    def call(self, input: object) -> str:
        """Keep raw runner input intact so the handler owns validation and refusals."""
        return self._handler.execute(input)

    def execute(self, command: Any) -> str:
        """Map SDK command fields to handler input, omitting None to preserve absent values."""
        return self._handler.execute({
            key: value
            for key in (
                "command", "path", "view_range", "file_text", "old_str", "new_str",
                "insert_line", "insert_text", "old_path", "new_path",
            )
            if (value := getattr(command, key, None)) is not None
        })

    def view(self, path: str, view_range: Optional[list[int]] = None) -> str:
        """View the file or directory at path. A view_range that is not None is forwarded unchanged."""
        args: dict[str, Any] = {"command": "view", "path": path}
        if view_range is not None:
            args["view_range"] = view_range
        return self._handler.execute(args)

    def create(self, path: str, file_text: str) -> str:
        """Create the file at path with file_text. The server refuses a path that already exists."""
        return self._handler.execute({
            "command": "create", "path": path, "file_text": file_text
        })

    def str_replace(self, path: str, old_str: str, new_str: Optional[str] = None) -> str:
        """Replace old_str with new_str; the server refuses an old_str that is absent or repeated."""
        args: dict[str, Any] = {"command": "str_replace", "path": path, "old_str": old_str}
        # An omitted new_str stays omitted. The server treats an absent new_str as ""
        # and so deletes old_str, as the server schema documents.
        if new_str is not None:
            args["new_str"] = new_str
        return self._handler.execute(args)

    def insert(self, path: str, insert_line: int, insert_text: str) -> str:
        """Insert insert_text after the first insert_line lines. The server refuses an insert_line greater than the line count."""
        return self._handler.execute({
            "command": "insert", "path": path,
            "insert_line": insert_line, "insert_text": insert_text,
        })

    def delete(self, path: str) -> str:
        """Delete the file or directory at path; the server withdraws its drawers. The memory root cannot be deleted."""
        return self._handler.execute({"command": "delete", "path": path})

    def rename(self, old_path: str, new_path: str) -> str:
        """Move the file at old_path to new_path."""
        return self._handler.execute({
            "command": "rename", "old_path": old_path, "new_path": new_path
        })
