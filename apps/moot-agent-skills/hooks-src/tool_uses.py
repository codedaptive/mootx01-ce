import json


def tool_uses(transcript_path, *, main_session_only=False):
    """Yield (name, input) for parsed tool_use records in the transcript.

    The transcript is JSONL. Each line is parsed on its own; malformed lines
    and records are skipped. A tool_use record is an item of `message.content`
    whose `type` is "tool_use" and whose `name` is a string. Quoted text, tool
    results and plain lines are never yielded. By default, subagent entries
    are included. With main_session_only=True, entries whose `isSidechain`
    field is truthy are skipped, matching estimate_context_tokens.
    """
    if not transcript_path:
        return
    try:
        with open(transcript_path, "r", encoding="utf-8", errors="replace") as fh:
            for line in fh:
                line = line.strip()
                if not line:
                    continue
                try:
                    entry = json.loads(line)
                except Exception:
                    continue
                if not isinstance(entry, dict):
                    continue
                if main_session_only and entry.get("isSidechain"):
                    continue
                message = entry.get("message")
                if not isinstance(message, dict):
                    continue
                content = message.get("content")
                if not isinstance(content, list):
                    continue
                for item in content:
                    if not isinstance(item, dict) or item.get("type") != "tool_use":
                        continue
                    name = item.get("name")
                    if isinstance(name, str):
                        yield name, item.get("input")
    except Exception:
        return
