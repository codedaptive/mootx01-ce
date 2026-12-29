"""The test-case base class that binds a handler to a fresh stub (not collected by pytest)."""

import os
import sys
import unittest

from _canned_daemon import _CannedDaemon

# Lets the tests import moot_memory from a checkout without installing the package.
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from moot_memory import MootMemoryHandler


class _DaemonCase(unittest.TestCase):
    """Starts a fresh _CannedDaemon for each test and binds a handler to it."""

    def setUp(self):
        self.stub = _CannedDaemon()
        self.base_url = self.stub.start()
        self.h = MootMemoryHandler(base_url=self.base_url)

    def tearDown(self):
        self.stub.stop()

    def _sent_arguments(self):
        """Return the arguments of the single tools/call the stub received.

        Fails if the stub received any other number of requests, or a request
        that is not a tools/call naming the tool "memory".
        """
        bodies = self.stub.requests()
        self.assertEqual(len(bodies), 1, f"expected exactly one HTTP request, got {len(bodies)}")
        self.assertEqual(bodies[0].get("method"), "tools/call")
        self.assertEqual(bodies[0]["params"]["name"], "memory")
        return bodies[0]["params"]["arguments"]

    def _forwarded_arguments(self, input_):
        """Run one command through execute() and return the arguments it sent."""
        self.h.execute(input_)
        return self._sent_arguments()
