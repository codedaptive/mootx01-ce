"""Compose one hook script from its entry module and the sibling modules it imports.

Reproduces HookComposer's output for a source it accepts, following tooling's
HookSourceComposer, HookComposer, HookCompositionOrder, HookEntryRange (range only),
SiblingImport and PythonSourceLines (tools/moot-packager/Sources/MootPackagerCore).
Its refusals are not ported: tooling's HookComposerTests own them. The packager's
regeneration writes the shipped hooks; this port is the zone's byte-check oracle.

Run from apps/moot-agent-skills with: python3 tests/integration/compose_hook.py hooks-src/<entry>.py > <shipped file>
"""

import re
import sys
from itertools import dropwhile
from pathlib import Path

_BOOTSTRAP_MARKS = ("sys.path", "sys.dont_write_bytecode")
_FROM_IMPORT = re.compile(r"from \s*(\S*)(?!\S)\s*import(?=[\s(])(.*)", re.DOTALL)


def compose_hook(entry_file):
    """The composed text of the entry module at `entry_file` (a path or str)."""
    entry_path = Path(entry_file)
    # Bytes decoded with replacement, never text mode: no newline translation, like Swift.
    modules = {
        path.name[:-3]: path.read_bytes().decode("utf-8", errors="replace")
        for path in entry_path.parent.iterdir()
        if path.name.endswith(".py")
    }
    entry = entry_path.stem
    source = modules[entry]
    siblings = set(modules) - {entry}
    lines = {name: text.split("\n") for name, text in modules.items()}
    entry_lines = lines[entry]
    imports = _sibling_imports(entry_lines, siblings)
    if not imports:
        return source

    start, end = _entry_range(entry_lines, imports)
    block = "\n\n\n".join(
        f"# Composed from {module}.py.\n" + _body(lines[module], siblings)
        for module in _composition_order(entry, lines, siblings)
    )
    prefix = _drop_trailing_blank(entry_lines[:start])
    suffix = _drop_leading_blank(entry_lines[end + 1:])
    return "\n".join(prefix) + "\n\n\n" + block + "\n\n\n" + "\n".join(suffix)


def _is_blank(line):
    return line.strip() == ""


def _is_top_level(line):
    return bool(line) and not line[0].isspace() and line[0] != "#"


def _drop_leading_blank(lines):
    return list(dropwhile(_is_blank, lines))


def _drop_trailing_blank(lines):
    return _drop_leading_blank(lines[::-1])[::-1]


def _from_import(line):
    """For a column-0 `from <module> import <rest>` line: (module, rest), else None."""
    # `(?!\S)` keeps the module the whole non-space run, as Swift reads it (Python 3.10 has
    # no possessive quantifiers); a shorter match can only be empty, which is never a sibling.
    match = _FROM_IMPORT.match(line)
    return match.groups() if match else None


def _sibling_imports(lines, siblings):
    """Each top-level sibling import as (module, first line, last line), in source order."""
    found = []
    index = 0
    while index < len(lines):
        parsed = _from_import(lines[index])
        if parsed is None or parsed[0] not in siblings:
            index += 1
            continue
        code = parsed[1].split("#", 1)[0]
        last = index
        # A `(` left open on the first line runs to the first later raw line holding `)`.
        if "(" in code and ")" not in code:
            last = next((i for i in range(index + 1, len(lines)) if ")" in lines[i]), len(lines) - 1)
        found.append((parsed[0], index, last))
        index = last + 1
    return found


def _composition_order(entry, lines, siblings):
    """Depth first from the entry, each sibling after those it imports, each once."""
    order = []
    path = []

    def visit(module):
        path.append(module)
        for sibling, _, _ in _sibling_imports(lines.get(module, []), siblings):
            # A cycle is HookComposer's refusal; here it is skipped so nothing hangs.
            if sibling in path or sibling in order:
                continue
            visit(sibling)
            order.append(sibling)
        path.pop()

    visit(entry)
    return order


def _top_level_statements(lines, imports):
    """(first, last) of each top-level statement; a sibling import spans its own lines."""
    import_spans = {first: last for _, first, last in imports}
    statements = []
    index = 0
    while index < len(lines):
        if index in import_spans:
            statements.append((index, import_spans[index]))
            index = import_spans[index] + 1
        elif _is_top_level(lines[index]):
            end = index + 1
            while end < len(lines) and not _is_top_level(lines[end]) and not lines[end].startswith("#"):
                end += 1
            statements.append((index, end - 1))
            index = end
        else:
            index += 1
    return statements


def _entry_range(lines, imports):
    """(start, end) of the entry lines the composed siblings replace: from the path or bytecode
    bootstrap above the first sibling import (else that import), with the comments directly
    above it, through the last sibling import."""
    start = next((first for first, last in _top_level_statements(lines, imports) if first < imports[0][1]
                  and any(m in line for line in lines[first:last + 1] for m in _BOOTSTRAP_MARKS)), imports[0][1])
    while start > 0 and lines[start - 1].lstrip()[:1] == "#":
        start -= 1
    return start, imports[-1][2]


def _body(lines, siblings):
    """A sibling's lines without its sibling imports and the blank lines at either end."""
    dropped = {i for _, first, last in _sibling_imports(lines, siblings) for i in range(first, last + 1)}
    kept = [line for i, line in enumerate(lines) if i not in dropped]
    return "\n".join(_drop_trailing_blank(_drop_leading_blank(kept)))


if __name__ == "__main__":
    sys.stdout.buffer.write(compose_hook(sys.argv[1]).encode("utf-8"))
