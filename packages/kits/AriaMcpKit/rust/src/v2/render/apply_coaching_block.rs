use serde_json::Value;

/// Append a periodic coaching block to `content[0].text` of a non-error v2
/// result (ARIA_MCP_INTERFACE.md §12.4).
///
/// Unlike `apply_hint`, the block has no structuredContent key — it is text
/// only, appended after any hint line already present. Never on a refusal.
///
/// Called at the v2 dispatcher choke point when `mode_session_state.should_coach()`
/// returns true. Gated by the caller, but this function re-checks isError for
/// safety.
pub fn apply_coaching_block(mut result: Value, block: &str) -> Value {
    // Re-check: never mutate an error result.
    if result.get("isError").and_then(|v| v.as_bool()) == Some(true) {
        return result;
    }
    // Append coaching block to content[0].text after any hint already present.
    if let Some(content) = result.get_mut("content") {
        if let Some(arr) = content.as_array_mut() {
            if let Some(first) = arr.get_mut(0) {
                if let Some(obj) = first.as_object_mut() {
                    if let Some(text) = obj.get_mut("text") {
                        if let Some(s) = text.as_str() {
                            *text = Value::String(format!("{}\n{}", s, block));
                        }
                    }
                }
            }
        }
    }
    result
}
