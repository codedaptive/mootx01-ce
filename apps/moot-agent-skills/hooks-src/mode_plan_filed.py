from load_state import load_state
from save_state import save_state


def mode_plan_filed(data):
    tool_input = data.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    location = tool_input.get("location")
    if not isinstance(location, str) or not location.startswith("plans/"):
        return
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    if "plan_pending" not in state:
        return
    state["plan_filed"] = state.pop("plan_pending")
    # SECURITY: clear the location slug so a plan title does not persist in
    # the state file after the plan has been filed to the estate.
    state.pop("plan_location", None)
    save_state(session_id, state)
