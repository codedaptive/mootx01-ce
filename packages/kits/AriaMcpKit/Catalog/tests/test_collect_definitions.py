import pytest
from conftest import definition

from catalog_generator.collect_definitions import collect_definitions

A, B = "Catalog/operations/a.json", "Catalog/operations/b.json"


@pytest.mark.parametrize("operations, errors", [
    ({A: definition("a", name="x"), B: definition("b", name="x", lanes=["http"])}, []),
    ({A: definition("a", name="x"), B: definition("b", name="x", lanes=["http", "mcp"])},
     [f"{B}: name: 'x' used twice in lane mcp (also in {A})"]),
    ({A: definition("b"), B: definition("b")},
     [f"{A}: identity: 'b' does not match the file name 'a'", f"{B}: identity: duplicate identity 'b' (also in {A})",
      f"{B}: name: 'b' used twice in lane mcp (also in {A})"]),
])
def test_collect_definitions(operations, errors):
    definitions, found = collect_definitions(operations, False)
    assert found == errors
    assert [file for file, _ in definitions] == [A, B]
