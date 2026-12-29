from load_state import load_state
from save_state import save_state
from session_messages import ORIENT_MESSAGE, RECOVERY_MESSAGE
from warn_competing_direct_entry import warn_competing_direct_entry


def mode_session(data):
    session_id = data.get("session_id", "default")
    source = data.get("source", "")
    state = load_state(session_id)
    if source == "compact" or state.get("compacted"):
        # Context shrank: re-arm the meter and point at the handoff.
        state["compacted"] = False
        state["fired"] = []
        state["unknown_reported"] = False
        save_state(session_id, state)
        print(RECOVERY_MESSAGE.format(session_id=session_id))
        warn_competing_direct_entry()
        return
    if source == "clear":
        state["fired"] = []
        state["stop_nagged"] = False
        save_state(session_id, state)
    print(ORIENT_MESSAGE)
    warn_competing_direct_entry()
