"""Shared setup for the context-meter tests (test_context_meter.py and
test_context_tail_read.py): the hook module on sys.path, the transcript-line
builder, and the MeterCase base.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.

Each MeterCase test writes its own JSONL transcript and uses a unique session
id, so the hook's temp-dir state file never leaks between tests. Printing is
captured by patching builtins.print; MOOTX01_CONTEXT_WINDOW is cleared so
the window comes from the model id alone.
"""
import json
import os
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

_HOOKS_DIR = os.path.join(os.path.dirname(__file__), "..", "hooks")
sys.path.insert(0, os.path.abspath(_HOOKS_DIR))

import moot_hooks  # noqa: E402


def _usage_entry(model, total, sidechain=False):
    """One assistant transcript line whose usage sums to `total` tokens."""
    return json.dumps({
        "isSidechain": sidechain,
        "message": {
            "model": model,
            "usage": {
                "input_tokens": total - 1,
                "cache_read_input_tokens": 0,
                "cache_creation_input_tokens": 0,
                "output_tokens": 1,
            },
        },
    })


class MeterCase(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp(prefix="moot-meter-")
        self.session_id = "test-%s" % uuid.uuid4().hex
        self.env = patch.dict(os.environ)
        self.env.start()
        os.environ.pop("MOOTX01_CONTEXT_WINDOW", None)

    def tearDown(self):
        self.env.stop()
        try:
            os.remove(moot_hooks.state_path(self.session_id))
        except OSError:
            pass

    def transcript(self, *lines):
        path = os.path.join(self.dir, "transcript.jsonl")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write("\n".join(lines) + "\n")
        return path

    def run_context(self, path):
        printed = []
        with patch("builtins.print", side_effect=lambda *a, **k: printed.append(" ".join(str(x) for x in a))):
            moot_hooks.mode_context({"session_id": self.session_id, "transcript_path": path})
        return printed
