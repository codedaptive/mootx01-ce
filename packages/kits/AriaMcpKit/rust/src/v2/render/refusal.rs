use serde_json::{json, Value};

use super::{compact_text, V2OperationalRefusal, V2ResultMeta, V2_SURFACE_VERSION};

/// Project an expected operational refusal to MCP's error result shape.
pub fn refusal(
    tool: &str,
    refusal: &V2OperationalRefusal,
    meta: &V2ResultMeta,
) -> Value {
    let envelope = json!({
        "surface_version": V2_SURFACE_VERSION,
        "tool": tool,
        "error": refusal.as_value(),
        "meta": meta.as_value(),
    });
    json!({
        "content": [{ "type": "text", "text": compact_text(&refusal.message) }],
        "structuredContent": envelope,
        "isError": true,
    })
}
