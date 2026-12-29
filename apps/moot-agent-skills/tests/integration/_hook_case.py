"""Shared fixtures for the hook tests in this folder.

HookCase gives each test a private XDG_CACHE_HOME so hook state never leaks
between tests, and patches the daemon probe reachable. The transcript-line
helpers and the tool-name and plan constants are the inputs those tests share.
It holds no test methods, so importing it never collects a test twice.
"""

import importlib
import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import uuid
from contextlib import redirect_stdout
from unittest.mock import patch

# MOOT_HOOKS_DIR (when set) points the tests at the shipped single-file hooks;
# otherwise they load the source modules in hooks-src. moot_hooks holds only the
# names the entry uses itself; a test reads any other name through sibling().
SHIPPED_HOOKS_DIR = os.environ.get("MOOT_HOOKS_DIR")
HOOKS_DIR = (SHIPPED_HOOKS_DIR
             or os.path.join(os.path.dirname(__file__), "..", "..", "hooks-src"))
sys.path.insert(0, os.path.abspath(HOOKS_DIR))

import moot_hooks  # noqa: E402


def sibling(module):
    """The hooks-src module `module`, or moot_hooks itself when the tests run
    against the shipped hooks, where every sibling is composed into that one file."""
    return moot_hooks if SHIPPED_HOOKS_DIR else importlib.import_module(module)

# MCP-qualified tool names as Claude Code writes them into transcripts.
RECALL = "mcp__plugin_mootx01_memory__moot_recall_precise"
FILE_MEMORY = "mcp__plugin_mootx01_memory__moot_file_memory"
QUOTED_FILE_MEMORY = "mcp__mootx01__moot_file_memory"

PLAN_A = "# Refactor Auth Flow\n\n1. Extract the token store.\n"
PLAN_B = "# Ship The Meter\n\n1. Wire the hook.\n"

# Context-meter wording the hook must carry. Compared after whitespace is
# collapsed, so a message may break its lines anywhere.
GRANT_SENTENCE = ("session recalled restricted or secret memories under a grant, file the note "
                  "at the highest sensitivity of any material it recalled: name that "
                  "sensitivity explicitly (restricted or secret) in the moot_file_memory call.")
HANDOFF_GRANT_SENTENCE = ("A handoff filed restricted or secret is read back under the same "
                          "ceiling: the matching grant (`mootx01 unlock private` or "
                          "`mootx01 unlock secret`) must be live before search can find it.")

# One string that only the named rung's message contains, so a test can tell which
# rung printed. Rungs 30, 50 and 70 are named by their backticked checkpoint location;
# the other rungs mention a checkpoint without the backtick.
RUNG_MARKERS = {30: "checkpoint-30`", 50: "checkpoint-50`", 70: "checkpoint-70`",
                85: "POST-COMPACT HANDOFF"}


def tool_use_line(name, **tool_input):
    """A transcript line holding one assistant tool_use block."""
    return json.dumps({"message": {"role": "assistant", "content": [
        {"type": "tool_use", "name": name, "input": tool_input}]}})


def context_usage_line(input_tokens):
    """A transcript line whose assistant usage block reports `input_tokens` input tokens."""
    return json.dumps({"message": {"role": "assistant", "model": "claude-x", "usage": {
        "input_tokens": input_tokens}}})


def _one_line(text):
    """`text` with every run of whitespace collapsed to one space."""
    return " ".join(text.split())


def tool_result_line(text):
    """A transcript line holding a tool_result block whose text is `text`."""
    return json.dumps({"message": {"role": "user", "content": [
        {"type": "tool_result", "tool_use_id": "toolu_1", "content": text}]}})


def text_line(text):
    """A transcript line holding an ordinary assistant text block."""
    return json.dumps({"message": {"role": "assistant", "content": [
        {"type": "text", "text": text}]}})


def sidechain_line(line):
    """The transcript line `line`, marked as a subagent turn.

    The flag is top-level `isSidechain`, beside `message`: the key that
    estimate_context_tokens already reads. Takes a line from any helper above,
    so the same content can appear on the main chain or in a subagent.
    """
    entry = json.loads(line)
    entry["isSidechain"] = True
    return json.dumps(entry)


class HookCase(unittest.TestCase):
    """Isolates each test: private XDG cache for state files, daemon probe patched reachable."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="moot-hooks-")
        self.addCleanup(shutil.rmtree, self.root, True)
        self.home = os.path.join(self.root, "home")
        os.makedirs(self.home)
        env = patch.dict(os.environ, {"XDG_CACHE_HOME": os.path.join(self.root, "cache")})
        env.start()
        self.addCleanup(env.stop)
        reachable = patch("moot_hooks.is_daemon_reachable", return_value=True)
        reachable.start()
        self.addCleanup(reachable.stop)
        self.session_id = "t-%s" % uuid.uuid4().hex

    def capture(self, fn, data):
        """Call fn(data) and return what it printed to stdout."""
        buf = io.StringIO()
        with redirect_stdout(buf):
            fn(data)
        return buf.getvalue()

    def transcript(self, lines):
        """Write `lines` to a fresh JSONL transcript and return its path."""
        path = os.path.join(self.root, "transcript-%s.jsonl" % uuid.uuid4().hex)
        with open(path, "w", encoding="utf-8") as fh:
            for line in lines:
                fh.write(line + "\n")
        return path
