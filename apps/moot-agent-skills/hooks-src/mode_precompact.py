from handoff_filed import handoff_filed
from load_state import load_state
from save_state import save_state
from session_messages import NO_HANDOFF_MESSAGE


def mode_precompact(data):
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    state["compacted"] = True
    # Deliberately keep fired while the window is still full; clearing it here
    # would re-fire every rung on the way out. For source == "compact" or a set
    # compacted flag, mode_session clears fired, compacted and unknown_reported
    # and prints RECOVERY_MESSAGE. It also clears fired on source == "clear".
    save_state(session_id, state)
    # This hook cannot write the handoff itself: MCP tools belong to the agent.
    # It can make a missing handoff visible, which is all it does here.
    if not handoff_filed(data.get("transcript_path"), session_id):
        print(NO_HANDOFF_MESSAGE.format(session_id=session_id))
