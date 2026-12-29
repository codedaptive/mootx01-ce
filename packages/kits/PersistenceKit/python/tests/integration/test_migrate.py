import sqlite3

import pytest
import persistencekit


@pytest.mark.parametrize(
    "fail,seed,version",
    [(False, False, 2), (True, False, 2), (True, True, 1)],
    ids=["new-store", "new-store-failing-hop", "left-at-one"],
)
def test_migrate(tmp_path, program, ladder, fail, seed, version):
    path = tmp_path / "store.sqlite"
    if seed:
        schema = {"kit_id": "TestKit", "version": 1, "migrations": [ladder()["migrations"][0]]}
        assert persistencekit.migrate(path, schema, program=program) == 1
        with pytest.raises(persistencekit.StorageError) as caught:
            persistencekit.migrate(path, ladder(fail=fail), program=program)
        assert caught.value.case == "FrozenSchemaRequiresMigration"
        assert caught.value.version == 1
    else:
        assert persistencekit.migrate(path, ladder(fail=fail), program=program) == 2
    with sqlite3.connect(path) as db:
        assert db.execute("SELECT version FROM _storagekit_migrations WHERE kit_id = 'TestKit'").fetchone() == (version,)
