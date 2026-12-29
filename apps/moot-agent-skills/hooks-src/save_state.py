import json
import os

from state_path import state_path


def save_state(session_id, state):
    """Best-effort atomic persistence of `state` to the session state file.

    Writes to a sibling .tmp file first, then os.replace() so readers never
    see a partial write. os.open requests mode 0o600 when creating the
    temporary file; an existing temporary file keeps its permissions.
    """
    try:
        path = state_path(session_id)
        # SECURITY: atomic replace prevents partial-read races; request 0o600
        # for a new temporary file to protect plan metadata from other users.
        tmp = path + ".tmp"
        fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            json.dump(state, fh)
        os.replace(tmp, path)
    except Exception:
        pass
