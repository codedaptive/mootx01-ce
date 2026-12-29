from tool_uses import tool_uses
from writeback_data import WRITEBACK_MARKERS


def transcript_flags(transcript_path):
    """Return (used_moot, wrote_back) from main-session tool_use records.

    used_moot: some tool_use name contains "__moot_", the MCP-qualified form
    `mcp__<server>__moot_<tool>`, so the main session called a MOOTx01 tool.
    wrote_back: some tool_use name ends with one of WRITEBACK_MARKERS.
    Both are decided from parsed tool_use records with main_session_only=True
    (see tool_uses). Subagent entries, text blocks and tool results count for
    neither flag. Scanning stops once both flags are known.
    """
    used_moot = False
    wrote_back = False
    for name, _tool_input in tool_uses(transcript_path, main_session_only=True):
        if not used_moot and "__moot_" in name:
            used_moot = True
        if not wrote_back and name.endswith(WRITEBACK_MARKERS):
            wrote_back = True
        if used_moot and wrote_back:
            break
    return used_moot, wrote_back
