import json

from state_path import state_path


def load_state(session_id):
    """Load and return session state dict, or a fresh default state on any error."""
    try:
        with open(state_path(session_id), "r", encoding="utf-8") as fh:
            state = json.load(fh)
            if isinstance(state, dict):
                return state
    except Exception:
        pass
    return {"fired": [], "compacted": False, "stop_nagged": False,
            "unknown_reported": False}
