def approved_plan_text(data):
    """The approved plan text from an ExitPlanMode payload.

    `tool_response.plan` is checked first, then `tool_input.plan`; the first
    non-empty string wins. Returns None when neither holds a plan."""
    for container in (data.get("tool_response"), data.get("tool_input")):
        if isinstance(container, dict):
            plan = container.get("plan")
            if isinstance(plan, str) and plan.strip():
                return plan
    return None
