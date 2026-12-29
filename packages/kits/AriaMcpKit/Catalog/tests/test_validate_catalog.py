import pytest
from conftest import FIRST_PARTY

from catalog_generator.validate_catalog import validate_catalog

F = "Catalog/catalog.json"
BASE = {"format": 1, "mcp": {}, "http": {}}


@pytest.mark.parametrize("catalog, lanes, errors", [
    (BASE, ["mcp", "http"], []),
    (BASE | {"first_party": FIRST_PARTY}, ["mcp", "http", "first_party"], []),
    ({"mcp": {}, "http": {}}, ["mcp", "http"], [f"{F}: format: missing field"]),
    (BASE | {"format": 2}, ["mcp", "http"], [f"{F}: format: must be 1"]),
    (BASE | {"format": True}, ["mcp", "http"], [f"{F}: format: must be an integer"]),
    (BASE | {"mcp": {"x": 1}, "lanes": 1}, ["mcp", "http"], [f"{F}: lanes: unknown field", f"{F}: mcp.x: unknown field"]),
    (BASE | {"first_party": FIRST_PARTY | {"capabilities": "recall"}}, ["mcp", "http", "first_party"],
     [f"{F}: first_party.capabilities: must be an array of strings"]),
    (BASE | {"first_party": FIRST_PARTY | {"admitted_older": [{"contract_version": "1"}, 3]}},
     ["mcp", "http", "first_party"],
     [f"{F}: first_party.admitted_older[0].capability_digest: missing field",
      f"{F}: first_party.admitted_older[1]: must be an object"]),
])
def test_validate_catalog(catalog, lanes, errors):
    headers, found = validate_catalog(F, catalog)
    assert found == errors
    assert sorted(headers) == sorted(lanes)
