"""Argument extraction for the catalog-parity tests: the markdown argument
extractor and the dispatch by file type.

The name does not match test_*.py, so neither unittest discovery nor pytest
collects it as a test module.
"""
import json
import os

from argument_use import ArgumentUse
from catalog_support import (
    _BACKTICK_SPAN,
    _FRAGMENT,
    _NON_TOOL_NAMES,
    _TOOL_NAME,
    _schema_properties,
)


def _markdown_argument_uses(path: str, catalog: dict):
    """Extract argument objects from a markdown teaching file.

    Walks each line's backticked spans in order. A span that is a bare
    `moot_<name>` sets the current tool for the rest of the line. A span that
    is a `{...}` object, or a `"key":value` fragment (wrapped in braces), is
    parsed with json.loads. Placeholder values such as "<question>" are
    ordinary JSON strings and `{}` is a valid object with no keys. Other spans
    (`fetch.arguments`, `memory_id`) yield nothing here.

    An object seen after a tool name on its line binds to that tool. Objects
    seen with no tool name on their line bind, together, to the unique catalog
    tool whose inputSchema.properties covers the union of their top-level
    keys. Returns (uses, errors): an object that does not parse, or that
    cannot be bound to exactly one tool, is an error naming the file and line.
    """
    uses, errors = [], []
    base = os.path.basename(path)
    with open(path, encoding="utf-8") as f:
        lines = f.read().splitlines()
    for lineno, line in enumerate(lines, 1):
        tool = None
        unbound = []
        for m in _BACKTICK_SPAN.finditer(line):
            span = m.group(1)
            if _TOOL_NAME.match(span) and span not in _NON_TOOL_NAMES:
                tool = span
                continue
            if span.startswith("{") and span.endswith("}"):
                text = span
            elif _FRAGMENT.match(span):
                text = "{" + span + "}"
            else:
                continue
            try:
                obj = json.loads(text)
            except json.JSONDecodeError as exc:
                errors.append(
                    f"{base}:{lineno}: argument object does not parse as JSON "
                    f"({exc.msg}): {span}")
                continue
            if tool is None:
                unbound.append((span, obj))
            else:
                uses.append(ArgumentUse(base, lineno, tool, obj, span))
        if unbound:
            keys = set()
            for _, obj in unbound:
                keys |= set(obj.keys())
            candidates = sorted(
                name for name, entry in catalog.items()
                if keys and keys <= set(_schema_properties(entry)))
            if len(candidates) == 1:
                for span, obj in unbound:
                    uses.append(ArgumentUse(base, lineno, candidates[0], obj, span))
            else:
                errors.append(
                    f"{base}:{lineno}: argument object with no tool name on its line; "
                    f"key set {sorted(keys)} matches {candidates or 'no tool'}: "
                    + "; ".join(span for span, _ in unbound))
    return uses, errors


def _argument_uses(path: str, catalog: dict):
    """Dispatch argument extraction by file type.

    Markdown files go through _markdown_argument_uses. hooks.json is scanned
    for tool names but yields no argument uses.
    """
    base = os.path.basename(path)
    if base.endswith((".md", ".mdc")):
        return _markdown_argument_uses(path, catalog)
    return [], []
