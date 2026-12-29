use serde::Serialize;
use serde_json::{json, Value};

use super::{compact_text, V2ResultMeta, V2_SURFACE_VERSION};

/// Project typed success data to MCP's outer and structured result shapes.
pub fn success<T: Serialize>(
    tool: &str,
    data: &T,
    meta: &V2ResultMeta,
    text: &str,
) -> Result<Value, serde_json::Error> {
    let envelope = json!({
        "surface_version": V2_SURFACE_VERSION,
        "tool": tool,
        "data": serde_json::to_value(data)?,
        "meta": meta.as_value(),
    });
    Ok(json!({
        "content": [{ "type": "text", "text": compact_text(text) }],
        "structuredContent": envelope,
        "isError": false,
    }))
}
