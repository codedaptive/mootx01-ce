import json


def inject_context(hook_event_name, text):
    """Print the JSON form that carries `text` on PreToolUse and PostToolUse:
    `hookSpecificOutput.additionalContext`. No decision field is set, so the
    tool call proceeds. The hook relies on that field to deliver the text."""
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": hook_event_name,
        "additionalContext": text,
    }}))
