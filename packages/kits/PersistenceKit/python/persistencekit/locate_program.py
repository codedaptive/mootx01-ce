import os


def locate_program() -> str:
    target = os.environ.get("CARGO_TARGET_DIR")
    if not target:
        raise FileNotFoundError("CARGO_TARGET_DIR is not set: cannot locate the persistencekit program")
    path = os.path.join(target, "debug", "persistencekit")
    if not (os.path.isfile(path) and os.access(path, os.X_OK)):
        raise FileNotFoundError(f"persistencekit program not found or not executable: {path}")
    return path
