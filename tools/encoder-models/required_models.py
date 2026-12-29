#!/usr/bin/env python3
# Stays one file over 150 lines: its split cannot be proven to leave the generated Swift and
# PowerShell copies byte-identical where `make check-required-models` cannot pass.
"""required_models.py: tooling for distribution/required-models.tsv.

The TSV is the one list of the model packages every mootx01 install carries
(see its header). This script keeps its readers honest:

  required_models.py swift [OUT]   write the Swift port's generated copy
                                   (default: the committed path below)
  required_models.py ps1           write the generated block (package rows and the
                                   verify/fetch functions) into install.ps1 and
                                   scripts/install.ps1, which run without a checkout
  required_models.py check         fail when a generated copy (Swift, PowerShell)
                                   differs from the TSV; when a pin differs from the
                                   conversion manifest MANIFESTS names for its row
                                   (the apple rows: *-apple.json; the linux rows,
                                   which the Rust build installs: *-onnx.json);
                                   or when a PowerShell installer mentions one of the
                                   block's names outside it other than in the two
                                   allowed calls (PS1_ALLOWED_OUTSIDE). That last
                                   rule reads source lines: it cannot see a name a
                                   script assembles at run time (a concatenated
                                   string), and it is not a sandbox.
  required_models.py list PLATFORM print "<model_id> <release_tag> <asset> <sha256>"
                                   per package of PLATFORM (fetch-release.sh --required)
  required_models.py pins ID PLATFORM
                                   print "<release_tag> <asset> <sha256>" of one package

Exit status 0 on success, 1 on any drift or a malformed list.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TSV = ROOT / "distribution" / "required-models.tsv"
SWIFT = ROOT / "apps" / "mootx01" / "Sources" / "MootInstallerCore" / "Generated" / "RequiredModelsList.swift"
# The PowerShell installers that run without a checkout and so carry the rows
# inline, between these markers (a byte-for-byte generated block).
PS1_SCRIPTS = [ROOT / "install.ps1", ROOT / "scripts" / "install.ps1"]
PS1_TEMPLATE = ROOT / "tools" / "encoder-models" / "templates" / "required-models.ps1.in"
PS1_BEGIN = "# BEGIN GENERATED: required models (tools/encoder-models/required_models.py ps1; do not edit by hand)\n"
PS1_END = "# END GENERATED: required models\n"
# The functions the generated block defines; a redefinition outside the block
# would override them at run time, so `check` refuses one.
PS1_FUNCTIONS = ("Test-RequiredModelPath", "Get-RequiredModels", "Test-RequiredModel", "Install-RequiredModels")
MANIFESTS = {
    ("arctic-embed-s-w60", "apple"): "encoder-models-arctic-v2-apple.json",
    ("arctic-embed-s-w60", "linux"): "encoder-models-arctic-v2-onnx.json",
    ("gliclass-instruct-edge-v1", "apple"): "classifier-models-apple.json",
    ("gliclass-instruct-edge-v1", "linux"): "classifier-models-onnx.json",
    ("llmlingua2-mbert-v1", "apple"): "llmlingua-models-apple.json",
    ("llmlingua2-mbert-v1", "linux"): "llmlingua-models-onnx.json",
    ("minilm-l6-v2-w60", "linux"): "encoder-models-minilm-onnx.json",
    ("ms-marco-minilm-l6-cross-v1", "apple"): "cross-encoder-models-apple.json",
    ("ms-marco-minilm-l6-cross-v1", "linux"): "cross-encoder-models-onnx.json",
}
PLATFORMS = ("apple", "linux")


def rows() -> list[list[str]]:
    out = []
    for number, line in enumerate(TSV.read_text(encoding="utf-8").splitlines(), start=1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 6:
            sys.exit(f"required-models.tsv line {number}: expected 6 tab-separated columns, found {len(fields)}")
        if fields[1] not in PLATFORMS:
            sys.exit(f"required-models.tsv line {number}: platform {fields[1]!r} is not apple or linux")
        out.append(fields)
    return out


def swift_source() -> str:
    text = TSV.read_text(encoding="utf-8")
    if '"""#' in text:
        sys.exit("required-models.tsv contains the raw-string terminator")
    return (
        "// RequiredModelsList.swift\n"
        "//\n"
        "// .generated: DO NOT EDIT BY HAND. Byte copy of distribution/required-models.tsv,\n"
        "// written by `python3 tools/encoder-models/required_models.py swift`;\n"
        "// `make check-required-models` fails when the two differ. The Swift package\n"
        "// cannot reach a file outside apps/mootx01, so the list travels as this\n"
        "// literal; the Rust port reads the same file with include_str!.\n"
        "\n"
        "/// The required-model list, verbatim (see `RequiredModels` in the mootx01 target).\n"
        "public enum RequiredModelsList {\n"
        "    /// The text of distribution/required-models.tsv.\n"
        '    public static let tsv = #"""\n'
        + text
        + '"""#\n'
        "}\n"
    )


def ps1_block() -> str:
    body = "\n".join("\t".join(row) for row in rows())
    if "'@" in body:
        sys.exit("required-models.tsv contains the PowerShell here-string terminator")
    return PS1_BEGIN + PS1_TEMPLATE.read_text(encoding="utf-8").replace("@ROWS@", body) + PS1_END


def ps1_split(path: Path) -> tuple[bytes, str, str, str]:
    raw = path.read_bytes()
    bom = b"\xef\xbb\xbf" if raw.startswith(b"\xef\xbb\xbf") else b""
    text = raw[len(bom):].decode("utf-8")
    start = text.find(PS1_BEGIN)
    end = text.find(PS1_END, start + 1)
    if start < 0 or end < 0:
        sys.exit(f"{path.relative_to(ROOT)} has no generated required-models block markers")
    return bom, text[:start], text[start:end + len(PS1_END)], text[end + len(PS1_END):]


# The only forms in which the generated block's names may appear outside it:
# the two calls the installers make. Anything else that mentions a block name
# (a definition, an alias, a drive path, a scope prefix, a variable write) is
# refused, so code outside the block can never replace what the block defines.
PS1_ALLOWED_OUTSIDE = (
    re.compile(r"^\s*Install-RequiredModels\s+-ModelsRoot\s", re.IGNORECASE),
    re.compile(r"^\s*foreach\s*\(\s*\$\w+\s+in\s+Get-RequiredModels\s*\)", re.IGNORECASE),
)


def ps1_outside_block_problems(text: str) -> list[str]:
    """Every non-comment line outside the generated block that mentions one of
    its names (`PS1_FUNCTIONS`, `RequiredModelsTsv`; PowerShell names are
    case-insensitive) and, once its `PS1_ALLOWED_OUTSIDE` call is removed,
    still names one of them. An allowlist over script source lines, not an
    edit of a structured file."""
    names = [n.lower() for n in PS1_FUNCTIONS + ("RequiredModelsTsv",)]
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("#") or not any(n in line.lower() for n in names):
            continue
        # The allowed call's own span is removed; any block name left in the
        # rest of the line (a definition or alias after a `;`, a body that
        # redefines a function) is still refused.
        rest = line
        for form in PS1_ALLOWED_OUTSIDE:
            rest = form.sub("", rest, count=1)
        if any(n in rest.lower() for n in names):
            problems.append(f"mentions a generated-block name outside the block, line {number} of the rest: {line.strip()}")
    return problems


def check() -> int:
    failures = []
    for script in PS1_SCRIPTS:
        _bom, head, block, tail = ps1_split(script)
        failures.extend(f"{script.relative_to(ROOT)} {problem}" for problem in ps1_outside_block_problems(head + tail))
        if block != ps1_block():
            failures.append(f"{script.relative_to(ROOT)}'s generated block differs from distribution/required-models.tsv; "
                            "run: python3 tools/encoder-models/required_models.py ps1")
    if not SWIFT.exists() or SWIFT.read_text(encoding="utf-8") != swift_source():
        failures.append(f"{SWIFT.relative_to(ROOT)} differs from distribution/required-models.tsv; "
                        "run: python3 tools/encoder-models/required_models.py swift")
    seen = set()
    for model_id, platform, _tag, _asset, sha, files in rows():
        seen.add((model_id, platform))
        if len(sha) != 64 or any(c not in "0123456789abcdef" for c in sha):
            failures.append(f"{model_id} {platform}: tarball sha256 is not 64 lowercase hex")
        name = MANIFESTS.get((model_id, platform))
        if name is None:
            failures.append(f"{model_id} {platform}: no conversion manifest is named for this row")
            continue
        manifest = json.loads((ROOT / "tools" / "encoder-models" / name).read_text())
        expected = {}
        for entry in manifest["files"]:
            kind = entry.get("type")
            expected[entry["path"]] = ("dir:" if kind in ("aimodel_dir", "onnx_dir") else "") + entry["sha256"]
        pinned = dict(pin.split("=", 1) for pin in files.split(","))
        if pinned != expected:
            failures.append(f"{model_id} {platform}: pins {pinned} differ from {name} {expected}")
    for model_id, platform in MANIFESTS:
        if (model_id, platform) not in seen:
            failures.append(f"{model_id} has no {platform} row")
    for failure in failures:
        print(f"required-models: {failure}", file=sys.stderr)
    if not failures:
        print("✓ required-models.tsv: Swift and PowerShell copies in sync, pins equal the conversion manifests")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__, file=sys.stderr)
        return 1
    command = argv[0]
    if command == "swift":
        out = Path(argv[1]) if len(argv) > 1 else SWIFT
        out.write_text(swift_source(), encoding="utf-8")
        return 0
    if command == "ps1":
        for script in PS1_SCRIPTS:
            bom, head, _block, tail = ps1_split(script)
            script.write_bytes(bom + (head + ps1_block() + tail).encode("utf-8"))
        return 0
    if command == "check":
        return check()
    if command == "list" and len(argv) == 2:
        for model_id, platform, tag, asset, sha, _files in rows():
            if platform == argv[1]:
                print(model_id, tag, asset, sha)
        return 0
    if command == "pins" and len(argv) == 3:
        for model_id, platform, tag, asset, sha, _files in rows():
            if model_id == argv[1] and platform == argv[2]:
                print(tag, asset, sha)
                return 0
        print(f"required-models: no {argv[2]} row for {argv[1]}", file=sys.stderr)
        return 1
    print(__doc__, file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
