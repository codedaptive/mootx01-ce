"""Client-side tests for path validation, unknown-command refusal, and the create size cap.

These tests need no daemon.
"""

import os
import sys
import unittest
import uuid

# Lets the tests import moot_memory from a checkout without installing the package.
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from moot_memory import MootMemoryHandler


class TestPathValidation(unittest.TestCase):
    """Client-side input guard tests: path validation and unknown-command refusal. No daemon needed."""

    def setUp(self):
        # Path validation and unknown-command refusal happen before any HTTP request.
        self.h = MootMemoryHandler(base_url="http://placeholder.invalid")

    def test_rejects_dotdot_traversal(self):
        result = self.h.execute({"command": "view", "path": "/memories/../../etc/passwd"})
        self.assertIn("Error", result)

    def test_rejects_encoded_traversal(self):
        result = self.h.execute({"command": "view", "path": "/memories/%2e%2e/secrets"})
        self.assertIn("Error", result)

    def test_rejects_path_outside_memories(self):
        result = self.h.execute({"command": "view", "path": "/etc/passwd"})
        self.assertIn("Error", result)

    def test_unknown_command(self):
        result = self.h.execute({"command": "execute_shell", "path": "/memories"})
        self.assertIn("Error", result)
        self.assertIn("unknown command", result)


class TestCreateSizeCap(unittest.TestCase):
    """The client refuses create content over MAX_FILE_SIZE before any request. No daemon needed."""

    def setUp(self):
        # _create refuses file_text over MAX_FILE_SIZE before _mcp, so no request
        # is sent and the placeholder URL is never reached.
        self.h = MootMemoryHandler(base_url="http://placeholder.invalid")
        # Use a per-test suffix for the path; the client rejects the content before sending it.
        self.test_id = uuid.uuid4().hex[:8]

    def test_file_size_cap(self):
        path = f"/memories/big_{self.test_id}.txt"
        big = "x" * (100 * 1024 + 1)
        result = self.h.execute({
            "command": "create", "path": path, "file_text": big
        })
        self.assertIn("exceeds", result)


if __name__ == "__main__":
    unittest.main()
