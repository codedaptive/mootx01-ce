"""Every moot_* token in the agent-skills teaching files must be a catalog member.

Run from the repository root with:
    make test-one DIR=distribution/plugin
"""
import json
import os
import re
import unittest

from catalog_support import _AGENT_SKILLS_ROOT, _FIXTURES_DIR, _REPO_ROOT, _load_catalog


class TestAgentSkillsNameGate(unittest.TestCase):
    """Every moot_* token in the agent-skills teaching files must be a valid
    catalog member.

    This catches stale tool names (retired packet operations, old migration
    and federation names) that an agent reading the file would try to call
    and fail on. The catalog source of truth is the Swift tools/list fixture,
    which lists the 93 operations.

    The failure message names the file, the line, and the offending token so
    the author knows exactly where to update.
    """

    # Token names that are Python module filenames or hook identifiers,
    # not real MCP tool names. Same set as _NON_TOOL_NAMES in catalog_support.py.
    _NON_TOOL = frozenset({
        "moot_hooks",         # Python hook module filename (moot_hooks.py)
        "moot_update_check",  # Python hook module filename (moot_update_check.py)
        "moot_lens",          # prose wildcard prefix, not a tool name
    })

    @classmethod
    def setUpClass(cls):
        cls.catalog = _load_catalog("swift_tools_list.json")

    def test_agent_skills_tool_names_are_catalog_members(self):
        """Every moot_ token (matched by the pattern in the test body) in every file under
        apps/moot-agent-skills must be one of the 93 names in the fixture catalog.

        The gate walks the full tree so that new files cannot introduce stale
        names without a test failure. Files that cannot be decoded as UTF-8
        (binary assets) are skipped silently.

        Failures name the file, the line, and the offending token.
        """
        pattern = re.compile(r"\bmoot_(?:[a-z]+_)*[a-z]+")
        violations = []
        # A moved or renamed teaching directory would make os.walk yield
        # nothing, and the gate would pass having inspected no bytes. The
        # counts below (file count and token count) are what make an empty
        # violations list mean something. The named-file assertion below is a
        # second belt: the count catches the whole tree moving, and naming
        # all eight packager-composed files catches any one of them going
        # missing without the count falling enough to trip the floor.
        files_read = 0
        tokens_seen = 0
        files_walked: set[str] = set()
        for dirpath, _dirnames, filenames in os.walk(_AGENT_SKILLS_ROOT):
            for fname in filenames:
                path = os.path.join(dirpath, fname)
                try:
                    with open(path, encoding="utf-8") as f:
                        lines = f.read().splitlines()
                except (UnicodeDecodeError, PermissionError):
                    continue
                files_read += 1
                rel = os.path.relpath(path, _REPO_ROOT)
                files_walked.add(rel)
                for lineno, line in enumerate(lines, 1):
                    for m in pattern.finditer(line):
                        token = m.group(0)
                        tokens_seen += 1
                        if token in self._NON_TOOL:
                            continue
                        if token not in self.catalog:
                            violations.append(
                                f"{rel}:{lineno}: '{token}' is not in the v2 catalog"
                            )

        self.assertGreater(files_read, 50,
            f"only {files_read} readable files under {_AGENT_SKILLS_ROOT}; the "
            "teaching tree moved and this gate inspected almost nothing")
        self.assertGreater(tokens_seen, 500,
            f"only {tokens_seen} moot_ tokens found across {files_read} files; "
            "the teaching files no longer name operations and this gate is vacuous")

        # LoaderTeachingSetTests in tools/moot-packager proves this fixture lists
        # exactly what the v2 loader reads. Each file must be walked: a count
        # floor cannot catch one missing file.
        with open(os.path.join(_FIXTURES_DIR, "v2-teaching-files.json"), encoding="utf-8") as f:
            teaching_files = json.load(f)
        _PACKAGER_FILES = [
            os.path.join("apps", "moot-agent-skills", *p.split("/"))
            for p in [teaching_files["shared"], teaching_files["generic"],
                      *teaching_files["hosts"].values()]
        ]

        missing = [p for p in _PACKAGER_FILES if p not in files_walked]
        self.assertEqual(
            missing,
            [],
            "One or more packager-composed teaching files were not found in the walk "
            f"of {_AGENT_SKILLS_ROOT}. Missing paths (relative to repo root):\n"
            + "\n".join(missing)
            + "\n\nThe expected paths come from fixtures/v2-teaching-files.json, "
            "which LoaderTeachingSetTests in tools/moot-packager proves is exactly "
            "what the maintainer packager's v2 loader reads.",
        )

        self.assertEqual(violations, [],
            "Agent-skills files reference tool names not in the v2 catalog:\n"
            + "\n".join(violations)
            + "\n\nThe exact wrong answers guarded here are: "
            "moot_file_packet, moot_packet_get, moot_packet_lineage, "
            "moot_packet_list, moot_run_migration, moot_confirm_migration, "
            "moot_federated_search. Update or remove the offending entries.")


if __name__ == "__main__":
    unittest.main()
