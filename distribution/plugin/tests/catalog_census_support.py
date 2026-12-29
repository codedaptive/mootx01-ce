"""Census and prose checks for the catalog-parity tests: the raw brace-object
census, the catalog field union, and the prose identifier check.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import os

from argument_uses import _argument_uses
from catalog_support import (
    _BACKTICK_SPAN,
    _PROSE_IDENTIFIER,
    _PROSE_IDENTIFIER_ALLOWLIST,
    _schema_properties,
)


def _brace_objects(text: str) -> list[tuple[int, str]]:
    """Census: every brace-balanced `{...}` in `text` at nesting depth zero of
    the scan, as (line number, object text). Reads raw text, so it sees objects
    inside and outside backticks and inside fenced code blocks alike."""
    objects = []
    i = 0
    while i < len(text):
        if text[i] != "{":
            i += 1
            continue
        depth, j = 0, i
        while j < len(text):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        objects.append((text.count("\n", 0, i) + 1, text[i:j + 1]))
        i = j + 1
    return objects


def _unread_brace_objects(path: str, catalog: dict) -> list[str]:
    """Return every brace object in `path` that no ArgumentUse span contains."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    uses, _ = _argument_uses(path, catalog)
    base = os.path.basename(path)
    return [
        f"{base}:{lineno}: {obj}"
        for lineno, obj in _brace_objects(text)
        if not any(use.line == lineno and obj in use.span for use in uses)
    ]


def _catalog_field_union(catalog: dict) -> set[str]:
    """Every tool's inputSchema.properties keys, plus every `properties` key
    and every string `enum` member found at any depth of every tool's
    inputSchema and outputSchema. Enum members count because prose names
    allowed values (a preset, a depth level) in the same backticked form as
    argument keys, and a value the contract declares is resolved, not prose
    drift."""
    union = set()
    for entry in catalog.values():
        union |= set(_schema_properties(entry))
        stack = [entry.get("inputSchema") or entry.get("input_schema"), entry.get("outputSchema")]
        while stack:
            node = stack.pop()
            if isinstance(node, dict):
                props = node.get("properties")
                if isinstance(props, dict):
                    union |= set(props.keys())
                members = node.get("enum")
                if isinstance(members, list):
                    union |= {m for m in members if isinstance(m, str)}
                stack.extend(node.values())
            elif isinstance(node, list):
                stack.extend(node)
    return union


def _unresolved_prose_identifiers(path: str, fields: set[str]) -> list[str]:
    """Return file:line strings for every backticked single identifier in a
    markdown file that is not a tool name, not allowlisted, and not in `fields`."""
    base = os.path.basename(path)
    with open(path, encoding="utf-8") as f:
        lines = f.read().splitlines()
    unresolved = []
    for lineno, line in enumerate(lines, 1):
        for m in _BACKTICK_SPAN.finditer(line):
            word = m.group(1)
            if not _PROSE_IDENTIFIER.match(word) or word.startswith("moot_"):
                continue
            if word in _PROSE_IDENTIFIER_ALLOWLIST or word in fields:
                continue
            unresolved.append(
                f"{base}:{lineno}: `{word}` is not an argument key or result field of any v2 tool")
    return unresolved


def _pair_count(per_tool: dict[str, list[str]]) -> int:
    """Number of distinct (tool, key) pairs in one file's report row."""
    return sum(len(keys) for keys in per_tool.values())
