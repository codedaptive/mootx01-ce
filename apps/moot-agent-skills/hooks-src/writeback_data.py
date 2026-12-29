# Writeback tool names, as suffixes of the MCP-qualified tool name that a
# tool_use record carries (`mcp__<server>__moot_file_memory` ends with
# `__moot_file_memory`). transcript_flags matches these against the `name` of
# parsed tool_use records only (see tool_uses), so text, tool results and this
# hook's own banners that quote a tool name never count as a writeback. A bare
# `moot_file_memory` is not an MCP-qualified name and does not match.
WRITEBACK_MARKERS = (
    "__moot_file_memory",
    "__moot_file_fact",
    "__moot_link_memories",
    "__moot_write_journal",
    "__moot_update_memory",
    "__moot_confirm_memory",
)

STOP_REASON = (
    "[MOOTx01 writeback check] MOOTx01 memory tools were used in the main "
    "conversation (subagent calls are not counted), but no durable writeback "
    "happened (no moot_file_memory, moot_file_fact, moot_link_memories, "
    "moot_write_journal, moot_update_memory, or moot_confirm_memory). If "
    "this session produced durable decisions, preferences, corrections, or "
    "useful project facts, file them and write a brief journal entry now. "
    "If nothing durable happened, say so in one line and finish. If the "
    "MOOTx01 MCP tools are not available in this session, do not attempt or "
    "retry them — note the skipped writeback in one line and finish."
)
