from git_commit_pattern import GIT_COMMIT_PATTERN
from inject_context import inject_context
from load_state import load_state
from plan_capture_data import PLAN_LOCATION, PLAN_PRECOMMIT_MESSAGE
from project_name import project_name
from save_state import save_state


def mode_precommit_check(data):
    tool_input = data.get("tool_input")
    if not isinstance(tool_input, dict):
        return
    command = tool_input.get("command")
    if not isinstance(command, str) or not GIT_COMMIT_PATTERN.search(command):
        return
    session_id = data.get("session_id", "default")
    state = load_state(session_id)
    # One reminder per approved plan. plan_reminded is set here and cleared by
    # mode_plan_approved when a different plan is approved, so each new plan
    # gets one reminder. A reminder on every commit would stop being read.
    if not state.get("plan_pending") or state.get("plan_reminded"):
        return
    state["plan_reminded"] = True
    save_state(session_id, state)
    # mode_plan_approved writes plan_location together with plan_pending, so the
    # fallback runs when that value is missing or falsy in the state file. The
    # `untitled-plan` slug is the one plan_slug gives a plan with no usable title.
    location = state.get("plan_location") or PLAN_LOCATION.format(
        project=project_name(data.get("cwd")), slug="untitled-plan")
    inject_context("PreToolUse", PLAN_PRECOMMIT_MESSAGE.format(location=location))
