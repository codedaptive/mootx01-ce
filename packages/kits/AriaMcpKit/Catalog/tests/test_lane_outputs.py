import json

from conftest import FIRST_PARTY, definition

from catalog_generator.lane_outputs import lane_outputs


def test_lane_outputs():
    definitions = [
        definition("b2", name="beta", lanes=["mcp", "first_party"], lens_lane_order=2),
        definition("b1", name="beta", lanes=["first_party"]),
        definition("a", name="alpha"),
    ]
    outputs = lane_outputs({"mcp": {}, "http": {}, "first_party": FIRST_PARTY}, definitions)
    assert sorted(outputs) == [
        "Catalog/generated/first_party.json",
        "Catalog/generated/mcp.json",
        "Sources/AriaMCP/Generated/AriaCatalog+FirstParty.swift",
        "Sources/AriaMCP/Generated/AriaCatalog+MCP.swift",
    ]
    mcp = json.loads(outputs["Catalog/generated/mcp.json"])
    assert list(mcp) == ["operations"]
    assert [(op["identity"], "lanes" in op, op.get("lens_lane_order")) for op in mcp["operations"]] == [
        ("a", False, None), ("b2", False, 2)]
    assert "lens_lane_order" not in mcp["operations"][0]
    first_party = json.loads(outputs["Catalog/generated/first_party.json"])
    assert [op["identity"] for op in first_party["operations"]] == ["b1", "b2"]
    assert first_party["contract_version"] == "1.3.0" and first_party["admitted_older"][0]["capability_digest"] == "abc"
    assert b"static let firstPartyJSON = " in outputs["Sources/AriaMCP/Generated/AriaCatalog+FirstParty.swift"]
