import sqlite3

import pytest
import persistencekit


@pytest.mark.parametrize("case", ["values", "rollback", "boolean", "duplicate"])
def test_transact(tmp_path, program, case):
    path = tmp_path / "store.sqlite"
    with sqlite3.connect(path) as db:
        db.execute("CREATE TABLE items (id INTEGER UNIQUE, amount REAL, label TEXT, optional TEXT, data BLOB)")
    if case == "boolean":
        with pytest.raises(TypeError):
            persistencekit.transact(path, [("SELECT ?", [True])], program=program)
    elif case == "duplicate":
        with pytest.raises(persistencekit.StorageError) as caught:
            persistencekit.transact(path, [("SELECT 1 AS a, 2 AS a", [])], program=program)
        assert caught.value.case == "InvalidQuery"
        assert 'result column "a"' in str(caught.value)
    elif case == "rollback":
        with pytest.raises(persistencekit.StorageError) as caught:
            persistencekit.transact(path, [
                ("INSERT INTO items (id) VALUES (?)", [1]),
                ("INSERT INTO items (id) VALUES (?)", [1]),
            ], program=program)
        assert caught.value.case == "DuplicateKey"
        assert persistencekit.transact(path, [("SELECT id FROM items", [])], program=program) == [[]]
    else:
        result = persistencekit.transact(path, [
            ("INSERT INTO items VALUES (?,?,?,?,?)", [1, 1.5, "first", None, b"\x00\xab\xff"]),
            {"sql": "INSERT INTO items VALUES (?,?,?,?,?)", "params": [2, 2.25, "second", None, b"\x10"]},
            ("SELECT * FROM items ORDER BY id", []),
        ], program=program)
        assert result == [1, 1, [
            {"id": 1, "amount": 1.5, "label": "first", "optional": None, "data": b"\x00\xab\xff"},
            {"id": 2, "amount": 2.25, "label": "second", "optional": None, "data": b"\x10"},
        ]]
