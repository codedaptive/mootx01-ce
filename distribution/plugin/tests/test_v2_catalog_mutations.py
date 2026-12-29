# Small-files: tests only, sharing one parity case class and its mutated-copy helper.
"""Mutation tests for the catalog-parity checks, and the plan-filed hook call
(shape 5 in test_v2_catalog_parity.py's docstring): each mutation is applied
to a temp copy and checked through the same helper the real test uses.

Run from the repository root with:
    make test-one DIR=distribution/plugin
"""
import copy
import importlib.util
import io
import json
import os
import shutil
import sys
import tempfile
import unittest
import uuid
from unittest.mock import patch

from argument_key_failures import _argument_key_failures
from catalog_census_support import _catalog_field_union, _unresolved_prose_identifiers
from catalog_support import (
    _HOOKS_JSON,
    _HOOKS_PY,
    _SKILL_MD,
    _schema_properties,
)
from forbidden_argument_key_uses import _forbidden_argument_key_uses
from hook_bound_modes import _hook_bound_modes
from v2_catalog_parity_case import V2CatalogParityCase


class TestV2CatalogParity(V2CatalogParityCase):
    """The mutation and hook-call half of TestV2CatalogParity; the class in
    test_v2_catalog_parity.py lists the checks."""

    def _mutated_skill_copy(self, tmpdir: str, original: str, replacement: str) -> str:
        """Copy SKILL.md into tmpdir with one table cell replaced. Asserts the
        original text was present so the mutation is known to have applied."""
        with open(_SKILL_MD, encoding="utf-8") as f:
            content = f.read()
        self.assertIn(original, content, "mutation anchor not found in SKILL.md")
        copy = os.path.join(tmpdir, "SKILL.md")
        with open(copy, "w", encoding="utf-8") as f:
            f.write(content.replace(original, replacement, 1))
        return copy

    def test_mutation_unknown_key_in_table_cell_fails(self):
        """The production check must report an unknown key written into a
        SKILL.md table cell. The moot_memory_search row is mutated in a temp
        copy and checked through the same helper the real test uses."""
        with tempfile.TemporaryDirectory() as tmpdir:
            clean = os.path.join(tmpdir, "clean.md")
            shutil.copy(_SKILL_MD, clean)
            self.assertEqual(_argument_key_failures(clean, self.catalogs), [],
                "control: the unmutated copy must be clean")
            mutated = self._mutated_skill_copy(
                tmpdir,
                '`moot_memory_search` | `{"query":"<question>"}`',
                '`moot_memory_search` | `{"query":"<question>","bogus_key":1}`')
            failures = _argument_key_failures(mutated, self.catalogs)
        hits = [f for f in failures if "bogus_key" in f and "moot_memory_search" in f]
        self.assertEqual(len(hits), 2,
            f"expected bogus_key reported against moot_memory_search for both ports, got: {failures}")

    def test_mutation_id_argument_key_fails(self):
        """`id` written as an argument key in a SKILL.md table cell must be
        reported by the v1 key check and by the schema check."""
        with tempfile.TemporaryDirectory() as tmpdir:
            mutated = self._mutated_skill_copy(
                tmpdir,
                '`{"memory_id":"<memory UUID>"}`',
                '`{"id":"<memory UUID>"}`')
            forbidden = _forbidden_argument_key_uses(mutated, self.swift_catalog)
            failures = _argument_key_failures(mutated, self.catalogs)
        self.assertTrue(any("moot_memory_get" in f and "'id'" in f for f in forbidden),
            f"v1 key check did not report id: {forbidden}")
        self.assertTrue(any("moot_memory_get" in f and "'id'" in f for f in failures),
            f"schema check did not report id: {failures}")

    def test_mutation_unparseable_object_fails(self):
        """A backticked object that is not valid JSON is a failure naming the
        file and line, not a silently skipped example."""
        with tempfile.TemporaryDirectory() as tmpdir:
            mutated = self._mutated_skill_copy(
                tmpdir,
                '`{"query":"<question>"}`; relevance',
                '`{"query":<question>}`; relevance')
            failures = _argument_key_failures(mutated, self.catalogs)
        self.assertTrue(any("does not parse as JSON" in f and "SKILL.md:22" in f for f in failures),
            f"parse failure not reported with file and line: {failures}")

    def test_mutation_nested_predicate_key_fails(self):
        """A wrong nested key inside the dataset `where` fragment in SKILL.md
        must be reported with its dotted path, proving the fragment shape is
        validated through $ref and oneOf, not merely counted."""
        with tempfile.TemporaryDirectory() as tmpdir:
            mutated = self._mutated_skill_copy(
                tmpdir,
                '`"where":{"col":"status","op":"eq","val":"ready"}`',
                '`"where":{"column":"status","op":"eq","val":"ready"}`')
            failures = _argument_key_failures(mutated, self.catalogs)
        hits = [f for f in failures if "'where.column'" in f and "moot_dataset_query" in f
                and "SKILL.md:48" in f]
        self.assertEqual(len(hits), 2,
            f"expected where.column reported against moot_dataset_query for both ports, got: {failures}")

    def test_mutation_prose_identifier_rename_fails(self):
        """Renaming `intent` in SKILL.md prose to a word no tool contract carries
        must be reported by the prose identifier check, which names the SKILL.md line.

        The substitute is `intention`: `intents` cannot serve because it is a
        real field of moot_help's outputSchema and resolves cleanly. Both facts
        are asserted so the gate's premise is checked, not assumed."""
        fields = _catalog_field_union(self.swift_catalog)
        self.assertIn("intents", fields, "intents is expected as a moot_help output field")
        self.assertNotIn("intention", fields, "the mutation word must be absent from every contract")
        with tempfile.TemporaryDirectory() as tmpdir:
            clean = os.path.join(tmpdir, "clean.md")
            shutil.copy(_SKILL_MD, clean)
            self.assertEqual(_unresolved_prose_identifiers(clean, fields), [],
                "control: the unmutated copy must be clean")
            mutated = self._mutated_skill_copy(tmpdir, "`intent`", "`intention`")
            unresolved = _unresolved_prose_identifiers(mutated, fields)
        self.assertTrue(any(u.startswith("SKILL.md:12:") and "`intention`" in u for u in unresolved),
            f"prose check did not report SKILL.md:12 `intention`: {unresolved}")

    def test_plan_filed_hook_files_a_catalog_moot_file_memory_call(self):
        """hooks.json binds plan-filed to moot_file_memory. For each port, a call
        using only its inputSchema keys is dispatched through moot_hooks.main
        and files the pending plan. Only key membership is checked, not required
        keys or values. A Swift catalog copy with `location` renamed shows the
        key check can fail."""
        bound = _hook_bound_modes(_HOOKS_JSON)
        self.assertEqual(bound, {"plan-filed": "moot_file_memory"})
        mode = next(iter(bound))
        spec = importlib.util.spec_from_file_location("moot_hooks_catalog_test", _HOOKS_PY)
        moot_hooks = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(moot_hooks)

        tool_input = {
            "location": "plans/<project>/<slug>",
            "content": "<plan text>",
            "subject": "<subject>",
        }
        for port, catalog in self.catalogs.items():
            with self.subTest(port=port), tempfile.TemporaryDirectory() as tmpdir:
                self.assertTrue(
                    set(tool_input) <= set(_schema_properties(catalog["moot_file_memory"])),
                    f"{port}: moot_file_memory call has keys absent from the catalog",
                )
                session_id = "catalog-test-" + uuid.uuid4().hex
                data = {
                    "session_id": session_id,
                    "tool_name": "mcp__plugin_mootx01_memory__moot_file_memory",
                    "tool_input": tool_input,
                }
                with patch.dict(os.environ, {"XDG_CACHE_HOME": tmpdir}):
                    moot_hooks.save_state(session_id, {"plan_pending": "123456abcdef"})
                    with patch.object(sys, "argv", ["moot_hooks.py", mode]), \
                            patch.object(sys, "stdin", io.StringIO(json.dumps(data))), \
                            patch.object(sys, "stdout", new_callable=io.StringIO) as stdout:
                        with self.assertRaises(SystemExit) as exited:
                            moot_hooks.main()
                    self.assertEqual(exited.exception.code, 0)
                    self.assertEqual(stdout.getvalue(), "")
                    state = moot_hooks.load_state(session_id)
                self.assertNotIn("plan_pending", state)
                self.assertEqual(state.get("plan_filed"), "123456abcdef")

        mutated = copy.deepcopy(self.swift_catalog)
        properties = mutated["moot_file_memory"]["inputSchema"]["properties"]
        properties["room"] = properties.pop("location")
        self.assertTrue(set(tool_input) <= set(_schema_properties(self.swift_catalog["moot_file_memory"])))
        self.assertFalse(set(tool_input) <= set(_schema_properties(mutated["moot_file_memory"])))
        self.assertEqual(set(tool_input) - set(_schema_properties(mutated["moot_file_memory"])), {"location"})


if __name__ == "__main__":
    unittest.main()
