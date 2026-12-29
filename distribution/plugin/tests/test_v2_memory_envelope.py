"""Parser contract tests: both port fixtures expose the v2 memory envelope.

Run from the repository root with:
    make test-one DIR=distribution/plugin
"""
import json
import os
import unittest

from catalog_support import _FIXTURES_DIR


class TestV2MemoryEnvelope(unittest.TestCase):
    """Parser contract tests: both port fixtures must expose the v2 envelope shape."""

    def _load_fixture(self, name: str) -> dict:
        path = os.path.join(_FIXTURES_DIR, name)
        with open(path, encoding="utf-8") as f:
            return json.load(f)

    def _unwrap(self, fixture: dict) -> dict:
        """Strip the JSON-RPC envelope; return the result object."""
        return fixture.get("result", fixture)

    def _check_memory_list_envelope(self, fixture_name: str):
        data = self._load_fixture(fixture_name)
        result = self._unwrap(data)
        structured = result.get("structuredContent", {})
        d = structured.get("data", {})
        memories = d.get("memories")
        self.assertIsNotNone(memories,
            f"{fixture_name}: must have result.structuredContent.data.memories")
        self.assertIsInstance(memories, list)
        self.assertGreater(len(memories), 0, f"{fixture_name}: memories list must not be empty")
        for mem in memories:
            self.assertIn("memory_id", mem, f"{fixture_name}: row must have memory_id")
            self.assertIn("fetch", mem, f"{fixture_name}: row must have fetch reference")
            self.assertNotIn("location", mem,
                f"{fixture_name}: v2 list row must NOT have location; use moot_memory_get")
            self.assertNotIn("content", mem,
                f"{fixture_name}: v2 list row must NOT have content; use moot_memory_get")
            self.assertNotIn("superseded", mem,
                f"{fixture_name}: v2 list row must NOT have superseded; use state from moot_memory_get")

    def _check_memory_get_envelope(self, fixture_name: str):
        data = self._load_fixture(fixture_name)
        result = self._unwrap(data)
        structured = result.get("structuredContent", {})
        d = structured.get("data", {})
        memories = d.get("memories", [])
        self.assertGreater(len(memories), 0,
            f"{fixture_name}: must have at least one record at result.structuredContent.data.memories")
        mem = memories[0]
        self.assertIn("memory_id", mem, f"{fixture_name}: record must have memory_id")
        placement = mem.get("placement", {})
        self.assertIn("room", placement,
            f"{fixture_name}: placement must have room (= full original location string)")
        self.assertIn("wing", placement, f"{fixture_name}: placement must have wing")
        self.assertEqual(placement.get("wing"), "Agentic Memory",
            f"{fixture_name}: wing must be 'Agentic Memory' for harness-import locations")
        self.assertIn("content", mem, f"{fixture_name}: record must have content")
        self.assertIn("event_time", mem, f"{fixture_name}: record must have event_time")
        self.assertIn("state", mem, f"{fixture_name}: record must have state (active/superseded)")

    def test_swift_memory_list_v2_envelope(self):
        """Swift fixture must expose result.structuredContent.data.memories with v2 row shape."""
        self._check_memory_list_envelope("swift_memory_list.json")

    def test_rust_memory_list_v2_envelope(self):
        """Rust fixture must expose result.structuredContent.data.memories with v2 row shape."""
        self._check_memory_list_envelope("rust_memory_list.json")

    def test_swift_memory_get_v2_envelope(self):
        """Swift fixture must expose placement.room at result.structuredContent.data.memories[0]."""
        self._check_memory_get_envelope("swift_memory_get.json")

    def test_rust_memory_get_v2_envelope(self):
        """Rust fixture must expose placement.room at result.structuredContent.data.memories[0]."""
        self._check_memory_get_envelope("rust_memory_get.json")

    def test_both_ports_memory_list_have_same_row_keys(self):
        """Both port list fixtures must have the same key sets in their memory rows."""
        swift = self._load_fixture("swift_memory_list.json")
        rust = self._load_fixture("rust_memory_list.json")
        sw_mems = self._unwrap(swift)["structuredContent"]["data"]["memories"]
        rs_mems = self._unwrap(rust)["structuredContent"]["data"]["memories"]
        sw_keys = set(sw_mems[0].keys())
        rs_keys = set(rs_mems[0].keys())
        self.assertEqual(sw_keys, rs_keys,
            f"Port parity: Swift row keys {sw_keys} != Rust row keys {rs_keys}")


if __name__ == "__main__":
    unittest.main()
