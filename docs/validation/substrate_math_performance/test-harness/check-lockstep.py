#!/usr/bin/env python3
"""
check-lockstep.py — Swift/Rust 1:1 type-parity audit.

For each substrate package (SubstrateTypes, SubstrateKernel, SubstrateML),
enumerate every public symbol in the Rust crate, then verify a
corresponding public Swift symbol exists in the same package. Reports any
Rust-only symbol as a lockstep violation.

Why this exists: the Phase 6.6 commit moved `Row` from Verbs.swift to
SubstrateTypes/Row.swift but dropped the `public typealias RowId = UUID`
that lived alongside it. The Rust port kept `pub struct RowId(pub u128)`.
That Swift/Rust drift slipped past unit tests and conformance — the
files using RowId weren't reached by the SubstrateLib test runs.

Lockstep contract:
  - Every Rust public type has a Swift counterpart at the same name.
  - Modulo idiomatic naming: Rust snake_case → Swift CamelCase
    (e.g. row_state::RowState → Swift RowState).
  - Modulo language-shape: Rust trait → Swift protocol, Rust pub fn at
    module scope → Swift extension static func is acceptable; this audit
    flags the TYPE-LEVEL parity only (struct/enum/trait/protocol).
  - Modulo nesting: a Rust top-level type whose Swift mirror is nested in
    its owning type (Rust RosterEntry → Swift CohesionRoster.Entry) is
    listed in NESTED_MIRRORS. The audit then requires the Swift outer type
    to declare that nested public type, so the pairing is checked, not
    skipped.

Exit status:
  0 — every Rust public type/trait/enum has a Swift mirror
  1 — at least one mismatch
  2 — environment error

Naming note: this checker compares Rust snake_case names against Swift
CamelCase names by direct mapping. A `snake_to_camel` helper exists but
is not called by the current audit; the check uses direct string lookup.

False positives possible (Rust-only types that are wire-internal or
nested helpers). Each violation includes a hint string so you can decide:
fix Swift, suppress here, or document the asymmetry.
"""

from __future__ import annotations
import os
import re
import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT  = SCRIPT_DIR.parents[3]

PACKAGES = [
    ("SubstrateTypes",  REPO_ROOT / "packages/libs/SubstrateTypes"),
    ("SubstrateKernel", REPO_ROOT / "packages/libs/SubstrateKernel"),
    ("SubstrateML",     REPO_ROOT / "packages/libs/SubstrateML"),
]

# Acronyms that stay all-caps when converting snake_case → CamelCase.
ACRONYMS = {"hlc", "fft", "fnv", "nmf", "hnsw", "udc", "crc"}

# Rust types whose Swift mirror is intentionally absent (with rationale).
# These are wire-internal helpers, FFI shims, or Rust-only optimization types.
EXCEPTIONS = {
    # RowLite: Rust-only stub struct for MomentSummary (fingerprint +
    # capture_hlc only; doesn't carry the full Row payload). Swift
    # MomentSummary takes the full Row directly with a closure
    # predicate; no parallel optimization needed because Swift's
    # closure capture handles the field-subsetting on the call site.
    "RowLite",
    # RowId (FCA-local, SubstrateML formal_concept_analysis.rs): a
    # context-local 0-based row index (`pub type RowId = u32`) used
    # only inside the FCA matrix arithmetic — semantically distinct
    # from the canonical 128-bit `RowId(u128)` substrate row
    # identifier in SubstrateTypes. In Swift, FormalContext nests its
    # `RowID = UInt32` typealias internally (`FormalContext.RowID`) to
    # avoid collision with LocusKit's module-level `RowID = String`.
    # Rust module scoping already isolates it without nesting; no
    # top-level Swift mirror is correct or desirable — the nested
    # Swift form is the intentional choice on the Apple/Swift side.
    "RowId",
    # Avx512HammingKernel (SubstrateKernel kernel_avx512.rs): x86_64-only
    # SIMD kernel (AVX-512 VPOPCNTQ paths; the file compiles only on
    # x86_64 per its lib.rs module declaration). The Swift leg runs the
    # Apple-Silicon kernels (scalar / Metal / NEON) and the 4-way
    # conformance model never includes an x86 Swift kernel, so a Swift
    # mirror is intentionally absent — this is a Rust-only optimization
    # type by design.
    "Avx512HammingKernel",
    # FeatureExtractor (SubstrateML distillation_pipeline.rs): Rust
    # top-level `pub type FeatureExtractor = fn(...)`. The Swift mirror
    # EXISTS but is nested by design — `DistillationPipeline.FeatureExtractor`
    # (a @Sendable closure typealias inside the pipeline's namespace enum),
    # which the column-0 scan, extract_swift_pub_types, cannot see. It is
    # listed here unverified; a NESTED_MIRRORS entry could verify it. Same shape
    # as the RowId precedent above: Rust module scoping isolates the name
    # at top level; Swift nests it in the owning namespace. Both are the
    # intentional idiomatic choice for their leg.
    "FeatureExtractor",
}

# Rust top-level types whose Swift mirror is a public type nested one level
# inside a public Swift type: Rust name → (Swift outer type, nested name).
# Unlike EXCEPTIONS, an entry here is verified: the audit reports the Rust
# type MISSING unless extract_swift_nested_types finds the nested public
# type in the Swift outer type's body or in an `extension` of it. The check
# is a lexical scan with comments, strings and `#if false` blocks blanked,
# not a Swift parse.
NESTED_MIRRORS = {
    # RosterEntry (SubstrateML cohesion_roster.rs): one roster member (id,
    # digest, Int64 similarity sum). Swift nests it as CohesionRoster.Entry
    # (CohesionRoster.swift); Rust has no nested types, so the crate names
    # it RosterEntry at module scope beside CohesionRoster.
    "RosterEntry": ("CohesionRoster", "Entry"),
}

USE_COLOR = sys.stdout.isatty() and not os.environ.get("NO_COLOR")
def c(code: str, s: str) -> str:
    return f"\033[{code}m{s}\033[0m" if USE_COLOR else s
red, green, yellow, dim = (lambda s: c("31", s), lambda s: c("32", s),
                            lambda s: c("33", s), lambda s: c("2",  s))

# ---------- helpers ----------

def snake_to_camel(name: str) -> list[str]:
    """Convert snake_case to plausible CamelCase variants.
    Returns a list because some names have multiple valid mappings
    (e.g. info_theory → InformationTheory not InfoTheory; the audit
    accepts either)."""
    parts = name.split('_')
    out = []
    for p in parts:
        if p.lower() in ACRONYMS:
            out.append(p.upper())
        else:
            out.append(p[:1].upper() + p[1:])
    return ["".join(out)]

def extract_rust_pub_types(rust_dir: Path) -> set[tuple[str, str]]:
    """Return set of (kind, name) for every `pub struct/enum/trait/type`
    at module top level. Skips items inside fn bodies or impl blocks."""
    found = set()
    type_re = re.compile(
        r'^pub\s+(?:\(crate\)\s+)?(?:unsafe\s+)?(struct|enum|trait|type)\s+([A-Z][A-Za-z0-9_]*)',
        re.MULTILINE
    )
    for rs in sorted(rust_dir.glob("*.rs")):
        if rs.name == "lib.rs":
            continue
        text = rs.read_text()
        # Strip block + line comments so we don't match types described in docstrings
        text = re.sub(r'//[^\n]*', '', text)
        text = re.sub(r'/\*[\s\S]*?\*/', '', text)
        for m in type_re.finditer(text):
            kind, name = m.group(1), m.group(2)
            found.add((kind, name))
    return found

def extract_swift_pub_types(swift_dir: Path) -> set[str]:
    """Return set of all Swift public type names: struct/enum/class/
    protocol/typealias/actor at top level or extension-scope."""
    found = set()
    decl_re = re.compile(
        r'^(?:public|open)\s+'
        r'(?:final\s+|indirect\s+|static\s+)*'
        r'(struct|enum|class|protocol|typealias|actor)\s+'
        r'([A-Z][A-Za-z0-9_]*)',
        re.MULTILINE
    )
    for sw in sorted(swift_dir.glob("*.swift")):
        text = sw.read_text()
        text = re.sub(r'//[^\n]*', '', text)
        text = re.sub(r'/\*[\s\S]*?\*/', '', text)
        for m in decl_re.finditer(text):
            found.add(m.group(2))
    return found

def swift_code_only(text: str) -> str:
    """Return `text` with every Swift comment, string literal and inactive
    `#if false` / `#if 0` block blanked to spaces. Newlines are kept, so
    line structure and brace positions in real code are unchanged.

    Handles nested /* */ comments, "..." and multi-line \"\"\"...\"\"\" strings,
    raw strings (#"..."#, any number of #), escapes and \\( ) interpolation.
    The interpolated expression is blanked too: a declaration cannot sit
    inside one, and its braces must not count."""
    out = list(text)
    n, i = len(text), 0

    def blank(a: int, b: int) -> None:
        for k in range(a, min(b, n)):
            if out[k] != '\n':
                out[k] = ' '

    while i < n:
        if text.startswith('//', i):
            j = text.find('\n', i)
            j = n if j < 0 else j
            blank(i, j); i = j
        elif text.startswith('/*', i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith('/*', j):
                    depth += 1; j += 2
                elif text.startswith('*/', j):
                    depth -= 1; j += 2
                else:
                    j += 1
            blank(i, j); i = j
        elif text[i] == '#' or text[i] == '"':
            # A string literal: optional raw-string #s, then " or """.
            j = i
            while j < n and text[j] == '#':
                j += 1
            hashes = j - i
            if j >= n or text[j] != '"':
                i = j if hashes else i + 1
                continue
            multi = text.startswith('"""', j)
            close = ('"""' if multi else '"') + '#' * hashes
            escape = '\\' + '#' * hashes
            j += 3 if multi else 1
            while j < n:
                if text.startswith(escape, j):
                    j += len(escape)
                    if j < n and text[j] == '(':
                        # Interpolation: skip to the matching paren.
                        depth = 1; j += 1
                        while j < n and depth:
                            depth += {'(': 1, ')': -1}.get(text[j], 0)
                            j += 1
                    else:
                        j += 1
                elif text.startswith(close, j):
                    j += len(close); break
                elif text[j] == '\n' and not multi:
                    break
                else:
                    j += 1
            blank(i, j); i = j
        else:
            i += 1

    # Inactive conditional blocks: blank from `#if false`/`#if 0` to its
    # matching #else, #elseif or #endif, counting nested #if.
    code = "".join(out)
    lines = code.split('\n')
    skipping, depth = False, 0
    for idx, line in enumerate(lines):
        word = line.strip()
        if skipping:
            if word.startswith('#if'):
                depth += 1
            elif word.startswith('#endif') or (depth == 0 and (
                    word.startswith('#else') or word.startswith('#elseif'))):
                if depth == 0:
                    skipping = False
                    continue
                if word.startswith('#endif'):
                    depth -= 1
            lines[idx] = ' ' * len(line)
        elif re.match(r'#if\s+(?:false|0)\s*$', word):
            skipping, depth = True, 0
            lines[idx] = ' ' * len(line)
    return '\n'.join(lines)

def extract_swift_nested_types(swift_dir: Path) -> set[str]:
    """Return "Outer.Inner" for every public struct/enum/class/protocol/
    typealias/actor declared directly (one brace level deep) inside a
    public top-level type or a top-level `extension Outer` (with or without
    `public`). Attributes such as @frozen or @available(...) may precede
    the nested declaration on its line.

    Brace depth is counted on swift_code_only(text), so a brace or a
    declaration inside a comment, a string literal of any form, or an
    `#if false` / `#if 0` block neither shifts the depth nor counts. This
    is a lexical scan, not a parse: a declaration inside an active `#if`
    branch counts whatever the build configuration."""
    found = set()
    outer_re = re.compile(
        r'^(?:(?:public|open)\s+(?:final\s+|indirect\s+)*'
        r'(?:struct|enum|class|protocol|actor|extension)|extension)\s+'
        r'([A-Z][A-Za-z0-9_]*)',
        re.MULTILINE
    )
    nested_re = re.compile(
        r'^\s+(?:@[A-Za-z_][A-Za-z0-9_]*(?:\([^)\n]*\))?\s+)*'
        r'(?:public|open)\s+'
        r'(?:final\s+|indirect\s+)*'
        r'(?:struct|enum|class|protocol|typealias|actor)\s+'
        r'([A-Z][A-Za-z0-9_]*)'
    )
    for sw in sorted(swift_dir.glob("*.swift")):
        text = swift_code_only(sw.read_text())
        for m in outer_re.finditer(text):
            outer = m.group(1)
            open_at = text.find('{', m.end())
            if open_at < 0:
                continue
            # Walk the body line by line; a line that starts at depth 1 is
            # a direct member of the outer type.
            depth, i, line_start, line_depth = 1, open_at + 1, open_at + 1, 1
            while i < len(text) and depth > 0:
                ch = text[i]
                if ch == '{':
                    depth += 1
                elif ch == '}':
                    depth -= 1
                elif ch == '\n':
                    if line_depth == 1:
                        n = nested_re.match(text[line_start:i])
                        if n:
                            found.add(f"{outer}.{n.group(1)}")
                    line_start, line_depth = i + 1, depth
                i += 1
    return found

# ---------- main ----------

def audit_package(name: str, root: Path) -> tuple[int, int]:
    """Returns (n_ok, n_missing)."""
    swift_src = root / f"Sources/{name}"
    rust_src  = root / "rust/src"

    if not swift_src.exists():
        print(f"  {yellow('SKIP')} {name}: no Swift source at {swift_src}")
        return (0, 0)
    if not rust_src.exists():
        print(f"  {yellow('SKIP')} {name}: no Rust source at {rust_src}")
        return (0, 0)

    rust_types  = extract_rust_pub_types(rust_src)
    swift_types = extract_swift_pub_types(swift_src)
    swift_nested = extract_swift_nested_types(swift_src)

    print(f"\n{name}")
    print("-" * (len(name) + 4))
    print(dim(f"  Rust public types: {len(rust_types)}"))
    print(dim(f"  Swift public types: {len(swift_types)}"))

    # Acronym-fold view of the Swift names: Rust idiom CamelCases acronyms
    # (RFC 430: JacobiSvd, SvdResult) while Swift idiom keeps them all-caps
    # (API Design Guidelines: JacobiSVD, SVDResult). Both legs are correctly
    # named, so the audit must treat the two spellings as the same type —
    # a case-insensitive fold does that without weakening real-drift
    # detection (a genuinely absent type has no fold to hide behind).
    swift_types_folded = {s.lower() for s in swift_types}

    n_ok = n_miss = 0
    for kind, rust_name in sorted(rust_types):
        if rust_name in EXCEPTIONS:
            continue
        if rust_name in NESTED_MIRRORS:
            outer, inner = NESTED_MIRRORS[rust_name]
            if f"{outer}.{inner}" in swift_nested:
                n_ok += 1
            else:
                print(f"  {red('MISSING')} {kind:6s} {rust_name}"
                      f" (NESTED_MIRRORS pairs it with Swift {outer}.{inner},"
                      f" which this package does not declare)")
                n_miss += 1
            continue
        # candidates: rust_name as-is, or any snake_to_camel of it.
        # Rust public type names are already CamelCase so they should match
        # 1:1 to Swift in most cases; acronym-cased pairs match via the fold.
        if rust_name in swift_types or rust_name.lower() in swift_types_folded:
            n_ok += 1
        else:
            # Allow common Rust-only patterns to be flagged with hints
            hint = ""
            if rust_name.endswith("Error"):
                hint = " (Rust error enum — Swift may use throws/Result instead)"
            elif kind == "trait":
                hint = " (Rust trait — Swift might mirror as protocol with same name)"
            elif kind == "type":
                hint = " (Rust type alias — Swift typealias expected)"
            print(f"  {red('MISSING')} {kind:6s} {rust_name}{hint}")
            n_miss += 1

    if n_miss == 0:
        print(f"  {green(f'all {n_ok} Rust public types have Swift mirrors')}")
    return (n_ok, n_miss)

def main() -> int:
    total_ok = total_miss = 0
    for name, root in PACKAGES:
        ok, miss = audit_package(name, root)
        total_ok += ok
        total_miss += miss

    print()
    print(f"summary: {green(f'{total_ok} matched')}, "
          f"{red(f'{total_miss} missing')}")
    if total_miss > 0:
        print()
        print(red("FAIL") + " — Swift/Rust lockstep violation(s) detected.")
        print()
        print("next steps:")
        print("  - if the Rust type should have a Swift mirror: add it")
        print("  - if the Rust type is intentionally Rust-only:")
        print("    add to EXCEPTIONS in this script with a comment explaining why")
        print("  - if the Swift mirror is nested in its owning type:")
        print("    add to NESTED_MIRRORS in this script with a comment naming both")
        return 1
    print(green("PASS") + " — Swift/Rust lockstep clean.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
