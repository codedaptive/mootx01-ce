"""The text a caller sees for one parsed JSON-RPC reply."""

from typing import Any

# Returned when a reply is nested too deeply for its text to be rendered. str() and repr()
# recurse through the nesting, and the reply comes from the daemon, so this client does not
# bound the depth. The prefix matches the other decoding failures in MootMemoryHandler._mcp.
_TOO_DEEP_REPLY = "Error: MCP call failed: reply is nested too deeply to display"


def _reply_text(body: Any) -> str:
    """Return the text a caller sees for one parsed JSON-RPC reply. Never raises.

    _render_reply builds the text. A reply nested past the interpreter's recursion
    limit makes it raise RecursionError, and that case returns _TOO_DEEP_REPLY instead,
    so the caller gets text (SPEC I-3).
    """
    try:
        return _render_reply(body)
    except RecursionError:
        return _TOO_DEEP_REPLY


def _render_reply(body: Any) -> str:
    """Build the text for one parsed JSON-RPC reply. May raise RecursionError on depth.

    A JSON-RPC error object becomes "Error: <message>", or "Error: <error>" when the
    object has no non-empty string message. A result's text is taken only from its
    first content entry (content[0]), and only when that entry is a dict whose "text"
    value is a str. Later entries are not scanned, and no type tag is checked. A result
    the server marks isError: true gets the "Error: " prefix unless its text already
    starts with "Error:". A result with isError false, or without the flag, passes its
    text through unchanged. When content[0] gives no string text, the text is the dict
    repr of the whole reply.
    """
    if not isinstance(body, dict):
        return f"Error: MCP call failed: reply is not a JSON object: {body!r}"
    error = body.get("error")
    if error is not None:
        message = error.get("message") if isinstance(error, dict) else None
        if not isinstance(message, str) or not message:
            message = str(error)
        return f"Error: {message}"
    result = body.get("result")
    if not isinstance(result, dict):
        return str(body)
    # The dict repr of the whole reply is built only when content[0] gives no string text.
    # A deep key beside a valid content[0] text is then never rendered, so it cannot fail
    # the reply.
    text = None
    content = result.get("content")
    if isinstance(content, list) and content and isinstance(content[0], dict):
        first = content[0].get("text")
        if isinstance(first, str):
            text = first
    if text is None:
        text = str(body)
    if result.get("isError") is True and not text.startswith("Error:"):
        text = "Error: " + text
    return text
