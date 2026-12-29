import json

import pytest
from conftest import definition, sources

from catalog_generator.build_catalog import build_catalog

FRAGMENT_DEF = definition(input_schema={"$fragment": "obj"})


@pytest.mark.parametrize("files, errors", [
    ({k: v for k, v in sources(definition()).items() if k != "Catalog/catalog.json"},
     ["Catalog/catalog.json: (root): missing file"]),
    (sources(definition(lanes=["first_party"]), fragments={"spare": {}}),
     ["Catalog/operations/moot_ping.json: lanes: first_party definition without a first_party header",
      "Catalog/fragments/spare.json: (root): used by no definition"]),
    (sources(definition()) | {"Catalog/fragments/f.json": b"0.5"}, ["Catalog/fragments/f.json: (root): non-integer number 0.5"]),
])
def test_build_catalog_errors(files, errors):
    assert build_catalog(files) == ({}, errors)


def test_build_catalog():
    outputs, errors = build_catalog(sources(FRAGMENT_DEF, fragments={"obj": {"type": "object"}}))
    assert errors == []
    assert sorted(outputs) == ["Catalog/generated/mcp.json", "Sources/AriaMCP/Generated/AriaCatalog+MCP.swift"]
    assert json.loads(outputs["Catalog/generated/mcp.json"])["operations"][0]["input_schema"] == {"type": "object"}
