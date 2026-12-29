"""Fixture-backed parity tests for plugin teaching and the ARIA v2 catalog.

The fixtures under tests/fixtures/ are captured from the real v2 binaries
(Swift and Rust) by `make plugin-fixtures-capture` (tests/fixtures/capture.py
over stdio, scratch database) or `make plugin-fixtures`
(the maintainer packager's capture script, in-memory serve).
Tool names in plugin skill, command and rule files and hooks.json, and
argument keys and field names in the markdown teaching files, are checked
against the fixture catalog; tool names the hooks print are checked by
integration/test_hook_output_tool_names.py. One plan-filed hook call is checked against
each catalog's input keys and dispatched to the hook; this does not check every
hook argument key.

Guarded shapes, exactly:

1. Inline JSON objects in the markdown files (SKILL.md, mootx01-start.md,
   mootx01-memory.mdc): every backticked `{...}` is parsed with json.loads and
   bound to the nearest preceding backticked `moot_<name>` on the same line.
2. Inline key:value fragments in the markdown files: a backticked
   `"key":value` span is wrapped in braces and parsed the same way. Objects and
   fragments on a line with no tool name bind to the unique catalog tool whose
   inputSchema.properties covers the union of their top-level keys; zero or
   several candidates is a failure naming the file and line.
   Keys are checked recursively: nested objects and array items are validated
   against the property's schema ($ref, oneOf and items are followed), so a
   dataset predicate's `col`/`op`/`val` are checked, not just counted.
3. Fenced code blocks: none of the three markdown files contains one. The
   census test scans every `{...}` in the raw text and fails on any object
   that the inline extractor did not read, so a fenced object is reported
   rather than silently skipped.
4. Prose identifiers: every backticked single identifier in the markdown files
   (pattern ^[a-z][a-z0-9_]*$, not a tool name) must be a key in some tool's
   inputSchema or outputSchema properties at any depth, or a string enum
   member of either schema, unless it is in the
   documented allowlist.
5. Hook calls: hooks.json binds plan-filed to moot_file_memory. For each port,
   a call whose keys are in that tool's catalog is dispatched through
   moot_hooks.main and must file the pending plan. The check does not validate
   required keys or values. A Swift catalog copy with `location` renamed
   demonstrates that the call's key check can fail.

The plan-filed hook call (shape 5) and the mutation tests that prove the
checks can fail are in test_v2_catalog_mutations.py. The helpers are in
catalog_support.py, catalog_census_support.py, v2_catalog_parity_case.py and
the argument modules (argument_use.py, argument_uses.py, hook_bound_modes.py,
argument_key_failures.py, checked_keys_by_file.py,
forbidden_argument_key_uses.py).

Run from the repository root with:
    make test-one DIR=distribution/plugin
Set PYTEST_ARGS="-s" to see the census.
"""
import os
import re
import unittest

from argument_key_failures import _argument_key_failures
from catalog_census_support import (
    _brace_objects,
    _catalog_field_union,
    _pair_count,
    _unread_brace_objects,
    _unresolved_prose_identifiers,
)
from catalog_support import (
    _TEACHING_FILES,
    _V1_FORBIDDEN,
    _V1_FORBIDDEN_PATTERNS,
    _schema_properties,
)
from checked_keys_by_file import checked_keys_by_file
from forbidden_argument_key_uses import _forbidden_argument_key_uses
from v2_catalog_parity_case import V2CatalogParityCase
# Re-exported for integration/test_hook_output_tool_names.py, which puts tests/
# on sys.path and imports both names from this module.
from catalog_support import _extract_moot_tool_names, _load_catalog  # noqa: F401


class TestV2CatalogParity(V2CatalogParityCase):
    """Teaching tool names and markdown argument keys must exist in the v2
    catalog fixtures; the bound hook must file a plan for a call whose keys
    are in each catalog.

    Checks performed:
    - Extracted moot_* tool names in teaching files exist in both port catalogs.
    - Extracted markdown argument keys are checked against each tool's input schema in both ports.
    - The plan-filed hook files the pending plan for a call whose keys are in each catalog.
    - The v1 substring `location_prefix` is absent.
    - `id` is not used as a markdown argument key.
    - "teachme" as an argument key or call target is absent (prose mentions are fine).
    """

    def test_catalogs_have_tools(self):
        """Sanity: each fixture must contain exactly 93 tools.

        An exact count catches both directions: a fixture that regained the
        four retired packet operations (97 tools) passes a >=93 floor but
        fails here. The Swift twin keeps its own list of the real tools (realTools in
        PermissionsWriterTests+ClassificationInventory.swift) and compares it
        with the classification table; it asserts no count. apps/mootx01 moves
        that list with each catalog change.
        """
        self.assertEqual(len(self.swift_catalog), 93,
            f"Swift fixture has {len(self.swift_catalog)} tools, expected exactly 93; "
            "re-capture the fixture from the current server build")
        self.assertEqual(len(self.rust_catalog), 93,
            f"Rust fixture has {len(self.rust_catalog)} tools, expected exactly 93; "
            "re-capture the fixture from the current server build")

    def test_catalogs_are_identical(self):
        """Swift and Rust fixtures must expose the same tool names, and for every
        tool the same inputSchema and the same description."""
        swift_names = set(self.swift_catalog)
        rust_names = set(self.rust_catalog)
        only_swift = swift_names - rust_names
        only_rust = rust_names - swift_names
        self.assertEqual(only_swift, set(),
            f"Tools in Swift but not Rust: {sorted(only_swift)}")
        self.assertEqual(only_rust, set(),
            f"Tools in Rust but not Swift: {sorted(only_rust)}")
        differences = []
        for name in sorted(swift_names):
            sw, rs = self.swift_catalog[name], self.rust_catalog[name]
            if sw.get("inputSchema") != rs.get("inputSchema"):
                sw_props = sorted(_schema_properties(sw))
                rs_props = sorted(_schema_properties(rs))
                differences.append(
                    f"{name}: inputSchema differs (swift properties {sw_props}, "
                    f"rust properties {rs_props})")
            if sw.get("description") != rs.get("description"):
                differences.append(
                    f"{name}: description differs\n  swift: {sw.get('description')!r}\n"
                    f"  rust:  {rs.get('description')!r}")
        self.assertEqual(differences, [],
            "Port parity: tool contracts differ between fixtures:\n" + "\n".join(differences))

    def test_every_teaching_tool_name_exists_in_catalog(self):
        """Every moot_* name in teaching files must be in both v2 catalogs."""
        missing = [n for n in self.tool_names
                   if n not in self.swift_catalog or n not in self.rust_catalog]
        self.assertEqual(missing, [],
            f"Teaching files reference tool names not in the v2 catalog: {missing}\n"
            f"Fix the teaching file or update the fixture if the catalog changed.")

    def test_v1_forbidden_names_absent(self):
        """V1-only substrings must not appear in teaching files."""
        found = [tok for tok in _V1_FORBIDDEN if tok in self.text]
        self.assertEqual(found, [],
            f"V1-only names found in teaching files: {found}\n"
            "Remove v1 guidance from the skill/command/rule files and hooks.json.")

    def test_v1_id_argument_key_absent(self):
        """`id` must not be a top-level key of a backticked argument object in
        markdown teaching files. Prose mentions such as packet `id` are not
        argument uses."""
        found = []
        for path in _TEACHING_FILES:
            found.extend(_forbidden_argument_key_uses(path, self.swift_catalog))
        self.assertEqual(found, [],
            "V1 argument keys used in teaching files:\n" + "\n".join(found))

    def test_teachme_not_used_as_argument_or_call(self):
        """'teachme' must not appear as an argument key or call target.
        Prose such as 'teachme is gone' is legitimate v2 negative guidance;
        only 'teachme': or teachme() patterns are banned."""
        violations = []
        for pattern in _V1_FORBIDDEN_PATTERNS:
            matches = re.findall(pattern, self.text)
            if matches:
                violations.extend(matches)
        self.assertEqual(violations, [],
            f"'teachme' used as argument key or call in teaching files: {violations}\n"
            "Remove v1 argument key usage; prose 'teachme is gone' is allowed.")

    def test_every_argument_key_exists_in_catalog_schema(self):
        """Extracted markdown argument keys are checked against the attributed
        tool's input schema in both port catalogs; nodes without properties are
        unconstrained.

        Keys come from backticked argument objects and key:value fragments in
        the markdown files (see module docstring).
        A non-emptiness floor guards the check itself: SKILL.md must yield at
        least 10 (tool, key) pairs and all files together at least 12, so the
        test cannot pass because extraction found nothing.
        """
        failures = []
        for path in _TEACHING_FILES:
            failures.extend(_argument_key_failures(path, self.catalogs))
        self.assertEqual(failures, [],
            "Unknown argument keys in teaching files:\n" + "\n".join(failures))
        report = checked_keys_by_file()
        skill_pairs = _pair_count(report["SKILL.md"])
        total_pairs = sum(_pair_count(row) for row in report.values())
        self.assertGreaterEqual(skill_pairs, 10,
            f"SKILL.md yielded only {skill_pairs} (tool, key) pairs; the extractor "
            f"is not reading the call-pattern table")
        self.assertGreaterEqual(total_pairs, 12,
            f"All teaching files yielded only {total_pairs} (tool, key) pairs")

    def test_census_every_brace_object_is_read(self):
        """Every `{...}` in the raw text of each markdown teaching file, inside
        or outside backticks or code fences, must be inside a span the
        extractor turned into an ArgumentUse. Prints the census (pytest -s)
        and fails listing any object the extractor skipped."""
        skipped = []
        print("\nBrace-object census per markdown file:")
        for path in _TEACHING_FILES:
            base = os.path.basename(path)
            if not base.endswith((".md", ".mdc")):
                continue
            with open(path, encoding="utf-8") as f:
                objects = _brace_objects(f.read())
            print(f"  {base}: {len(objects)} brace objects at lines "
                  f"{sorted({lineno for lineno, _ in objects})}")
            skipped.extend(_unread_brace_objects(path, self.swift_catalog))
        self.assertEqual(skipped, [],
            "Brace objects the extractor did not read:\n" + "\n".join(skipped))

    def test_prose_identifiers_resolve_to_catalog_fields(self):
        """Every backticked single identifier in the three markdown files that
        is not a tool name must be a property key or string enum member at
        any depth of some tool's input or output schema, in both ports, unless
        it is in _PROSE_IDENTIFIER_ALLOWLIST."""
        unresolved = []
        for port, catalog in self.catalogs.items():
            fields = _catalog_field_union(catalog)
            for path in _TEACHING_FILES:
                if os.path.basename(path).endswith((".md", ".mdc")):
                    unresolved.extend(f"{port}: {u}" for u in _unresolved_prose_identifiers(path, fields))
        self.assertEqual(unresolved, [],
            "Prose identifiers not in any tool contract:\n" + "\n".join(unresolved))

    def test_file_memory_keys_are_pinned(self):
        """SKILL.md contributes exactly content, location and subject for
        moot_file_memory; no other teaching file contributes argument keys
        for that tool."""
        report = checked_keys_by_file()
        self.assertEqual(report["SKILL.md"].get("moot_file_memory"),
                         ["content", "location", "subject"])
        for base, row in report.items():
            if base not in ("SKILL.md",):
                self.assertNotIn("moot_file_memory", row,
                    f"{base}: unexpected moot_file_memory argument keys {row.get('moot_file_memory')}")

    def test_moot_update_memory_uses_memory_id_not_id(self):
        """Any teaching of moot_update_memory must use `memory_id`, not `id`."""
        # Enforced on every teaching file that mentions moot_update_memory, line
        # by line across the whole file. A bare `"id"` elsewhere (e.g. JSON-RPC id)
        # is not flagged unless it is written as `id` followed by `=` or `:`; the
        # pattern guards against teaching the wrong argument name.
        for path in _TEACHING_FILES:
            with open(path, encoding="utf-8") as f:
                content = f.read()
            if "moot_update_memory" not in content:
                continue
            # Any line in such a file that writes `id` followed by `=` or `:`
            # without `memory_id` on the same line fails.
            for lineno, line in enumerate(content.splitlines(), 1):
                if re.search(r'\bid\s*[=:]', line) and "memory_id" not in line:
                    self.fail(
                        f"{path}:{lineno}: uses `id` argument near moot_update_memory; "
                        f"use `memory_id` (v2 schema). Line: {line.strip()}"
                    )


if __name__ == "__main__":
    unittest.main()
