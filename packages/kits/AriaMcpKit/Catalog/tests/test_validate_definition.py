import pytest
from conftest import definition

from catalog_generator.validate_definition import validate_definition

F = "Catalog/operations/moot_ping.json"


@pytest.mark.parametrize("value, has_first_party, errors", [
    (definition(), False, []),
    (definition(lens_lane_order=3, lanes=["mcp", "first_party", "http"]), True, []),
    (definition(description=...), False, [f"{F}: description: missing field"]),
    (definition(extra=1), False, [f"{F}: extra: unknown field"]),
    (definition(identity="moot_ping", name="x") | {"identity": "other"}, False,
     [f"{F}: identity: 'other' does not match the file name 'moot_ping'"]),
    (definition(lanes=[]), False, [f"{F}: lanes: empty"]),
    (definition(lanes=["mcp", "web"]), False, [f"{F}: lanes[1]: unknown lane 'web'"]),
    (definition(effect="delete", read_only=False), False, [f"{F}: effect: must be one of read, write"]),
    (definition(provenance="x"), False,
     [f"{F}: provenance: must be one of community, federation, interface, product, recipe, vault"]),
    (definition(lanes=["http"], read_only=False), False, [f"{F}: read_only: an http definition must be read-only"]),
    (definition(effect="write"), False, [f"{F}: effect: a read-only definition must have effect read"]),
    (definition(lanes=["first_party"]), False, [f"{F}: lanes: first_party definition without a first_party header"]),
    (definition(requires=["vault", "net"]), False, [f"{F}: requires[1]: unknown capability 'net'"]),
    (definition(lens_lane_order=True), False, [f"{F}: lens_lane_order: must be an integer"]),
    (definition(output_schema=[]), False, [f"{F}: output_schema: must be an object or null"]),
    ([], False, [f"{F}: (root): must be an object"]),
])
def test_validate_definition(value, has_first_party, errors):
    assert validate_definition(F, value, has_first_party) == errors
