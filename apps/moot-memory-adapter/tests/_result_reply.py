"""Builds the canned JSON-RPC success reply for the client-contract tests (not collected by pytest)."""


def _result_reply(text, is_error=None):
    """Return a JSON-RPC success reply whose result carries one text block.

    is_error=None leaves the isError key out of the result. True or False sets it.
    """
    result = {"content": [{"type": "text", "text": text}]}
    if is_error is not None:
        result["isError"] = is_error
    return {"jsonrpc": "2.0", "id": 1, "result": result}
