import pytest
from conftest import definition, sources

from catalog_generator.run import run

MCP_JSON = "Catalog/generated/mcp.json"


def _tree(tmp_path, files):
    for path, data in files.items():
        (tmp_path / path).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / path).write_bytes(data)


@pytest.mark.parametrize("prepare, code, lines", [
    (None, 1, [f"{MCP_JSON}: missing", "Sources/AriaMCP/Generated/AriaCatalog+MCP.swift: missing"]),
    ("generate", 0, []),
    ("edit", 1, [f"{MCP_JSON}: stale"]),
    ("bad", 2, ["Catalog/operations/moot_ping.json: name: missing field"]),
])
def test_run(tmp_path, prepare, code, lines):
    _tree(tmp_path, sources(definition()))
    if prepare in ("generate", "edit"):
        assert run(tmp_path, False)[0] == 0
    if prepare == "edit":
        (tmp_path / MCP_JSON).write_bytes(b"{}\n")
    if prepare == "bad":
        _tree(tmp_path, sources(definition(name=...)))
    before = sorted(p.relative_to(tmp_path).as_posix() for p in tmp_path.rglob("*"))
    assert run(tmp_path, True) == (code, lines)
    assert sorted(p.relative_to(tmp_path).as_posix() for p in tmp_path.rglob("*")) == before
