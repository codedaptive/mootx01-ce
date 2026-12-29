//! `memory_tool_schema`: the `memory` tool's `tools/list` entry, shared by
//! `Dispatcher::new` and `Dispatcher::with_memory_tool_enabled`.

/// The `memory` (Anthropic memory_20250818) tool schema for `tools/list`.
///
/// Matches Swift `ToolProjection.memoryTool()` exactly: same name, same
/// description string, same ten properties (command, path, file_text, old_str,
/// new_str, view_range, insert_line, insert_text, old_path, new_path) plus the
/// `estateID` property that Swift's `withEstateID` injects, and `required:
/// ["command"]`. `insert_line` is an integer schema; `view_range` is a string
/// or a two-element integer array (`"type": ["string", "array"]`); every other
/// property is a string schema.
///
/// `memory` stays OUT of the v2 typed registry and OUT of the v2 capability
/// digest. It is appended to `tools/list` here when `memory_tool_enabled` is
/// true, and intercepted in `tools_call` before `surface.decode` is reached.
pub(super) fn memory_tool_schema() -> serde_json::Value {
    serde_json::json!({
        "name": "memory",
        "description": "Anthropic memory_20250818 compatible. Manages a virtual /memories filesystem backed by the MOOTx01 estate with governance: audit trail, lineage, sensitivity, confirmation state. Commands: view, create, str_replace, insert, delete, rename.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "command":     {"type": "string",  "description": "One of: view, create, str_replace, insert, delete, rename."},
                "path":        {"type": "string",  "description": "Virtual path under /memories."},
                "file_text":   {"type": "string",  "description": "File content for create."},
                "old_str":     {"type": "string",  "description": "Text to find for str_replace."},
                "new_str":     {"type": "string",  "description": "Replacement text for str_replace. Omit to delete old_str."},
                "view_range":  {"type": ["string", "array"], "items": {"type": "integer"}, "minItems": 2, "maxItems": 2, "description": "Optional line range for view: a 'start,end' string or a [start, end] integer pair. 1-based; end -1 means end of file."},
                "insert_line": {"type": "integer", "description": "Line number after which to insert (0 = beginning)."},
                "insert_text": {"type": "string",  "description": "Text to insert."},
                "old_path":    {"type": "string",  "description": "Source path for rename."},
                "new_path":    {"type": "string",  "description": "Destination path for rename."},
                "estateID":    {"type": "string",  "description": "Optional UUID of the open estate to target. Omit for the default estate."}
            },
            "required": ["command"]
        }
    })
}
