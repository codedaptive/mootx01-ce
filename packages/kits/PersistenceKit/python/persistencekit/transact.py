import os

from persistencekit.run_program import run_program


def transact(path, statements: list[tuple[str, list]] | list[dict], *, program=None) -> list:
    request = {"op": "transact", "path": os.fspath(path), "statements": [_bound(item) for item in statements]}
    outcomes = run_program(request, program)["statements"]
    return [_outcome(outcome) for outcome in outcomes]


def _bound(item) -> dict:
    sql, params = (item["sql"], item.get("params", [])) if isinstance(item, dict) else item
    return {"sql": sql, "params": [_param(value) for value in params]}


def _param(value):
    if isinstance(value, bool):
        raise TypeError("booleans are bitmap integers: use 0 or 1")
    if isinstance(value, (bytes, bytearray)):
        return {"blob": bytes(value).hex()}
    return value


def _outcome(outcome):
    if "rows" in outcome:
        return [{column: _value(cell) for column, cell in row.items()} for row in outcome["rows"]]
    return outcome["changes"]


def _value(cell):
    if isinstance(cell, dict):
        return bytes.fromhex(cell["blob"])
    return cell
