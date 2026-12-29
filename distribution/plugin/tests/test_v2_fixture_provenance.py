# Small-files: tests only, sharing one fixture loader and the registry pin readers.
"""Smoke checks of the captured fixture files: presence, no home paths, paging
shape, tools_list/help agreement, and help digests bound to the registry pin.

Run from the repository root with:
    make test-one DIR=distribution/plugin
"""
import json
import os
import unittest

from catalog_support import _FIXTURES_DIR, _REGISTRY_JSON, _load_catalog


class TestFixtureProvenance(unittest.TestCase):
    """Smoke-check the fixture files themselves."""

    def _assert_present(self, name: str):
        path = os.path.join(_FIXTURES_DIR, name)
        self.assertTrue(os.path.exists(path), f"Missing fixture: {path}")

    def _load(self, name: str) -> dict:
        with open(os.path.join(_FIXTURES_DIR, name), encoding="utf-8") as f:
            data = json.load(f)
        return data.get("result", data)["structuredContent"]["data"]

    def test_fixtures_carry_no_absolute_home_paths(self):
        """A capture records which build produced it. When that record is an
        absolute path it names the capturing machine's home directory, which
        discloses a private layout and tells a later reader nothing they can
        use. These fixtures are published verbatim, and recapture rewrites the
        provenance value every time, so the check belongs in the suite rather
        than in a reviewer's eye. Replace the value with a build description
        ("rust port, debug build") instead of deleting the key: provenance is
        worth keeping, the path is not.
        """
        for name in sorted(os.listdir(_FIXTURES_DIR)):
            if not name.endswith(".json"):
                continue
            with open(os.path.join(_FIXTURES_DIR, name), encoding="utf-8") as f:
                content = f.read()
            for prefix in ("/Users/", "/home/", "/root/"):
                self.assertNotIn(
                    prefix, content,
                    f"{name}: carries an absolute home path starting {prefix!r}. "
                    "Replace the capture's provenance value with a build "
                    "description before committing.")

    def test_swift_file_memory_fixture_present(self):
        self._assert_present("swift_file_memory.json")

    def test_rust_file_memory_fixture_present(self):
        self._assert_present("rust_file_memory.json")

    def test_paging_fixtures_shape(self):
        """For both ports: page1 has has_more true and a next_cursor string,
        page2 has has_more false, and the get batch holds 50 records each with
        placement.room, content and state."""
        for port in ("swift", "rust"):
            page1 = self._load(f"{port}_memory_list_page1.json")
            self.assertIs(page1.get("has_more"), True, f"{port} page1: has_more must be true")
            self.assertIsInstance(page1.get("next_cursor"), str,
                f"{port} page1: next_cursor must be a string")
            page2 = self._load(f"{port}_memory_list_page2.json")
            self.assertIs(page2.get("has_more"), False, f"{port} page2: has_more must be false")
            batch = self._load(f"{port}_memory_get_batch.json")["memories"]
            self.assertEqual(len(batch), 50, f"{port} batch: expected 50 records")
            for i, record in enumerate(batch):
                self.assertIn("room", record.get("placement", {}),
                    f"{port} batch[{i}]: placement.room missing")
                self.assertIn("content", record, f"{port} batch[{i}]: content missing")
                self.assertIn("state", record, f"{port} batch[{i}]: state missing")

    # ------------------------------------------------------------------
    # Help-fixture digests bound to the authoritative registry pin
    # ------------------------------------------------------------------

    def _help_digest(self, fixture_name: str) -> str:
        """Return result.structuredContent.meta.capability_digest from a help fixture."""
        with open(os.path.join(_FIXTURES_DIR, fixture_name), encoding="utf-8") as f:
            data = json.load(f)
        return data["result"]["structuredContent"]["meta"]["capability_digest"]

    def _registry_identity(self) -> str:
        """Return catalogIdentity from the authoritative registry artifact."""
        with open(_REGISTRY_JSON, encoding="utf-8") as f:
            reg = json.load(f)
        return reg["catalogIdentity"]

    def _help_operations(self, fixture_name: str) -> dict:
        """Return {operation name: operation entry} from a moot_help fixture.

        Each entry carries input_schema (the help fixture's spelling of the
        key that tools_list fixtures call inputSchema).
        """
        with open(os.path.join(_FIXTURES_DIR, fixture_name), encoding="utf-8") as f:
            data = json.load(f)
        ops = data["result"]["structuredContent"]["data"].get("operations", [])
        return {o["name"]: o for o in ops}

    def test_swift_tools_list_names_match_help_names(self):
        """swift_tools_list.json and swift_moot_help.json must describe the same catalog:
        identical name sets and identical per-operation inputSchema.

        The name check catches a rename in one fixture but not the other. The
        schema check catches an added or renamed argument key: the digest gate
        names the help fixture, so if the catalog moves and only the help
        fixture is recaptured, the tools_list schema stays stale. All 93 input
        schemas match today; this assertion goes red if one fixture is
        recaptured and the other is not. When either check fails, recapture
        both swift_tools_list.json AND swift_moot_help.json from the same server.
        """
        tl = _load_catalog("swift_tools_list.json")
        ops = self._help_operations("swift_moot_help.json")
        self.assertEqual(
            set(tl.keys()),
            set(ops.keys()),
            "swift_tools_list.json tool names do not match swift_moot_help.json "
            "operation names. Recapture both fixtures from the same server.",
        )
        # Per-operation schema comparison. tools_list carries inputSchema; help
        # carries input_schema. Report the operation name, not just a boolean.
        mismatches = [
            name for name in tl
            if tl[name].get("inputSchema") != ops[name].get("input_schema")
        ]
        self.assertEqual(
            mismatches,
            [],
            "inputSchema mismatch between swift_tools_list.json and "
            "swift_moot_help.json for operations: "
            + ", ".join(mismatches)
            + ". Recapture both fixtures from the same server.",
        )

    def test_rust_tools_list_names_match_help_names(self):
        """rust_tools_list.json and rust_moot_help.json must describe the same catalog:
        identical name sets and identical per-operation inputSchema.

        See test_swift_tools_list_names_match_help_names for the rationale.
        When either check fails, recapture both rust_tools_list.json AND
        rust_moot_help.json from the same server.
        """
        tl = _load_catalog("rust_tools_list.json")
        ops = self._help_operations("rust_moot_help.json")
        self.assertEqual(
            set(tl.keys()),
            set(ops.keys()),
            "rust_tools_list.json tool names do not match rust_moot_help.json "
            "operation names. Recapture both fixtures from the same server.",
        )
        mismatches = [
            name for name in tl
            if tl[name].get("inputSchema") != ops[name].get("input_schema")
        ]
        self.assertEqual(
            mismatches,
            [],
            "inputSchema mismatch between rust_tools_list.json and "
            "rust_moot_help.json for operations: "
            + ", ".join(mismatches)
            + ". Recapture both fixtures from the same server.",
        )

    def test_swift_help_digest_matches_registry(self):
        """swift_moot_help.json capability_digest must equal catalogIdentity in the registry.

        When the catalog moves and the fixture is not recaptured, this digest
        changes in the registry but not in the fixture, making the test go red.
        The fix is to recapture the fixture from a server advertising the
        new catalog, not to update the literal in this file. Recapture both
        swift_moot_help.json AND swift_tools_list.json so both fixtures reflect
        the same catalog (test_swift_tools_list_names_match_help_names gates that).
        """
        self.assertEqual(
            self._help_digest("swift_moot_help.json"),
            self._registry_identity(),
            "swift_moot_help.json capability_digest does not match catalogIdentity in "
            f"{_REGISTRY_JSON}. Recapture both swift_moot_help.json and "
            "swift_tools_list.json from a server at the registered catalog.",
        )

    def test_rust_help_digest_matches_registry(self):
        """rust_moot_help.json capability_digest must equal catalogIdentity in the registry.

        Recapture both rust_moot_help.json AND rust_tools_list.json so both
        fixtures reflect the same catalog.
        """
        self.assertEqual(
            self._help_digest("rust_moot_help.json"),
            self._registry_identity(),
            "rust_moot_help.json capability_digest does not match catalogIdentity in "
            f"{_REGISTRY_JSON}. Recapture both rust_moot_help.json and "
            "rust_tools_list.json from a server at the registered catalog.",
        )


if __name__ == "__main__":
    unittest.main()
