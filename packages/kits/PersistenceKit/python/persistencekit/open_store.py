import os

from persistencekit.run_program import run_program


def open_store(path, *, program=None) -> None:
    run_program({"op": "open", "path": os.fspath(path)}, program)
