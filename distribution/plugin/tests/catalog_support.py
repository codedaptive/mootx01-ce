"""Shared paths, constants and loaders for the plugin's catalog tests
(test_v2_catalog_parity.py, test_v2_catalog_mutations.py,
test_v2_fixture_provenance.py, test_v2_memory_envelope.py,
test_skill_drift_gate.py, test_agent_skills_name_gate.py,
test_skim_depth_gate.py).

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import json
import os
import re

_FIXTURES_DIR = os.path.join(os.path.dirname(__file__), "fixtures")
_PLUGIN_DIR = os.path.join(os.path.dirname(__file__), "..")

# Registry artifact that records the catalog identity the fixtures must match.
# Reading this file at test time (not pasting the digest literal) proves the
# fixture was captured from the server that the registry pins — not from an
# older build that happened to have the same schema.
_REGISTRY_JSON = os.path.normpath(os.path.join(
    _PLUGIN_DIR, "..", "..", "packages", "kits", "AriaMcpKit", "Registry",
    "aria-v2-selected-release.json"
))

_HOOKS_JSON = os.path.join(_PLUGIN_DIR, "hooks", "hooks.json")
_HOOKS_PY = os.path.join(_PLUGIN_DIR, "hooks", "moot_hooks.py")
_SKILL_MD = os.path.join(_PLUGIN_DIR, "skills", "mootx01-memory", "SKILL.md")

# Teaching files that are searched for `moot_*` tool name mentions and
# argument objects: the three markdown files and hooks.json, not hook source.
_TEACHING_FILES = [
    _SKILL_MD,
    os.path.join(_PLUGIN_DIR, "commands", "mootx01-start.md"),
    os.path.join(_PLUGIN_DIR, "rules", "mootx01-memory.mdc"),
    _HOOKS_JSON,
]

# V1-only tokens that must not appear anywhere in teaching files. These are
# substring bans: `location_prefix` has no prose use in the v2 bundle.
# The seven retired tool names are also banned from the distribution/plugin
# teaching files. TestAgentSkillsNameGate enforces the same constraint across
# the agent-skills directory via its per-file catalog-membership check.
_V1_FORBIDDEN = [
    "location_prefix",
    "moot_file_packet",
    "moot_packet_get",
    "moot_packet_lineage",
    "moot_packet_list",
    "moot_run_migration",
    "moot_confirm_migration",
    "moot_federated_search",
]
# V1-only argument keys. `id` is banned as a top-level key of an argument
# object extracted from markdown. Prose such as "packet `id`" is fine.
_V1_FORBIDDEN_ARGUMENT_KEYS = ["id"]
# "teachme" as an argument key or call target (not as a substring in prose).
# The v2 bundle legitimately writes "teachme is gone" as negative guidance.
_V1_FORBIDDEN_PATTERNS = [
    r'"teachme"\s*:', r"'teachme'\s*:", r"\bteachme\s*=", r"\bteachme\s*\(",
]

_BACKTICK_SPAN = re.compile(r"`([^`]+)`")
# A bare tool name: must end in a letter so `moot_lens_*` is not matched.
_TOOL_NAME = re.compile(r"^moot_(?:[a-z]+_)*[a-z]+$")
# The tool name at the end of a hooks.json matcher such as `mcp__.*__moot_file_memory`.
_MATCHER_TOOL = re.compile(r"__(moot_(?:[a-z]+_)*[a-z]+)$")
# A backticked key:value fragment such as `"where":{...}`; wrapped in braces it is an object.
_FRAGMENT = re.compile(r'^"[A-Za-z_][A-Za-z0-9_]*"\s*:')
# A backticked prose identifier such as `memory_id` or `has_more`.
_PROSE_IDENTIFIER = re.compile(r"^[a-z][a-z0-9_]*$")
# Backticked prose words that are neither an argument key nor a result field.
# Each entry states why the word is legitimate teaching text.
_PROSE_IDENTIFIER_ALLOWLIST = {
    "teachme": "the removed v1 argument, named only as negative guidance (SKILL.md)",
    "retryable": "error-envelope recovery field named in SKILL.md recovery guidance; "
                 "no tool outputSchema in the fixtures declares it",
    "mootx01": "the binary and Homebrew formula name (mootx01-start.md)",
}
_NON_TOOL_NAMES = frozenset({
    # Hook script names in hooks.json's command lines, not MCP tool calls.
    "moot_hooks",
    "moot_update_check",
    # `moot_lens_*` appears in prose as a wildcard pattern for the lens family.
    # The bare `moot_lens` is not a real tool; the catalog has moot_lens_<name> entries.
    "moot_lens",
})


# ---------------------------------------------------------------------------
# Paths used by the skill gate tests
# ---------------------------------------------------------------------------

_REPO_ROOT = os.path.abspath(os.path.join(_PLUGIN_DIR, "..", ".."))

# The embedded Rust install bundle: the copy the installer ships. It is generated from the
# teaching source, not edited by hand.
_INSTALL_BUNDLE_V2 = os.path.join(
    _REPO_ROOT, "apps", "mootx01", "rust", "src", "embedded", "install-bundle-v2.json"
)

_AGENT_SKILLS_ROOT = os.path.join(_REPO_ROOT, "apps", "moot-agent-skills")


def _load_catalog(fixture_name: str) -> dict:
    """Load a tools/list fixture and return a mapping of tool name to tool entry."""
    path = os.path.join(_FIXTURES_DIR, fixture_name)
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    result = data.get("result", data)
    tools = result.get("tools", [])
    return {t["name"]: t for t in tools}


def _schema_properties(tool_entry: dict) -> dict:
    """Return inputSchema.properties for a catalog tool entry (empty if absent)."""
    schema = tool_entry.get("inputSchema") or tool_entry.get("input_schema") or {}
    return schema.get("properties", {})


def _teaching_text() -> str:
    """Return concatenated content of all teaching files."""
    parts = []
    for p in _TEACHING_FILES:
        with open(p, encoding="utf-8") as f:
            parts.append(f.read())
    return "\n".join(parts)


def _extract_moot_tool_names(text: str) -> list[str]:
    """Return all distinct `moot_*` tool name candidates found in `text`.

    Only considers identifiers that end with a letter (not underscore), to
    avoid matching wildcard patterns like `moot_lens_*` that appear in prose.
    Known non-tool names (Python script names) are excluded.
    """
    candidates = set(re.findall(r"\bmoot_(?:[a-z]+_)*[a-z]+", text))
    return sorted(candidates - _NON_TOOL_NAMES)
