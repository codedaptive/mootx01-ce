import pytest
import persistencekit


@pytest.fixture
def program():
    return persistencekit.locate_program()


@pytest.fixture
def ladder():
    def make(fail=False):
        table = {"name": "items", "columns": [{"name": "id", "type": "int"}], "primary_key": ["id"]}
        second = (
            {"op": "custom", "sqlite": "INSERT INTO missing_table VALUES (1)"}
            if fail else
            {"op": "add_column", "table": "items", "column": {"name": "label", "type": "text", "nullable": 1}}
        )
        return {"kit_id": "TestKit", "version": 2, "migrations": [
            {"from_version": 0, "to_version": 1, "operations": [{"op": "create_table", "table": table}]},
            {"from_version": 1, "to_version": 2, "operations": [second]},
        ]}
    return make
