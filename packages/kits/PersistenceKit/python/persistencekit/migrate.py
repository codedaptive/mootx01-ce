import os

from persistencekit.run_program import run_program


def migrate(path, schema: dict, *, program=None) -> int:
    return run_program({"op": "migrate", "path": os.fspath(path), "schema": schema}, program)["version"]
