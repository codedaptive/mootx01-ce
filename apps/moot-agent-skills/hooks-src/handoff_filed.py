from tool_uses import tool_uses


def handoff_filed(transcript_path, session_id):
    """True when this session's transcript holds a moot_file_memory tool call
    whose `location` is `session/<session_id>/handoff`. Subagent entries count
    too. Only tool_use records count (see tool_uses): the location string in a
    text block, in a tool result, or in the body of another note does not."""
    location = "session/%s/handoff" % session_id
    for name, tool_input in tool_uses(transcript_path):
        if (name.endswith("__moot_file_memory")
                and isinstance(tool_input, dict)
                and tool_input.get("location") == location):
            return True
    return False
