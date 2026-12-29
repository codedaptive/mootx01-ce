import pytest

from catalog_generator.expand_fragments import expand_fragments

D = "Catalog/operations/d.json"


@pytest.mark.parametrize("fragments, schema, expanded, errors", [
    ({"id": {"type": "string"}}, {"properties": {"x": {"$fragment": "id"}}},
     {"properties": {"x": {"type": "string"}}}, []),
    ({"outer": {"items": [{"$fragment": "inner"}]}, "inner": {"type": "integer"}}, {"$fragment": "outer"},
     {"items": [{"type": "integer"}]}, []),
    ({}, {"a": {"$fragment": "nope"}}, {"a": None}, [f"{D}: input_schema.a: missing fragment 'nope'"]),
    ({"a": {"x": {"$fragment": "b"}}, "b": {"$fragment": "a"}}, {"$fragment": "a"}, None,
     ["Catalog/fragments/b.json: (root): fragment cycle a -> b -> a"]),
    ({"id": {}, "spare": {}}, {"$fragment": "id"}, {}, ["Catalog/fragments/spare.json: (root): used by no definition"]),
    ({"id": {}}, {"p": {"$fragment": "id", "type": "x"}}, None,
     [f"{D}: input_schema.p: $fragment must be the only key, with a string value",
      "Catalog/fragments/id.json: (root): used by no definition"]),
])
def test_expand_fragments(fragments, schema, expanded, errors):
    result, found = expand_fragments(fragments, [(D, "input_schema", schema)])
    assert found == errors
    if expanded is not None:
        assert result == {(D, "input_schema"): expanded}
