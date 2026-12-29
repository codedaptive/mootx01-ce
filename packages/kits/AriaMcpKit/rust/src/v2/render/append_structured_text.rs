use serde_json::{json, Value};

/// Recursively rebuild `value` with object keys in sorted order.
///
/// serde_json's `preserve_order` feature is on in this build graph, so a
/// `Map` keeps insertion order; the trailing text block must serialize with
/// sorted keys to match the Swift twin's `.sortedKeys` byte for byte.
fn sorted_keys(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: std::collections::BTreeMap<&String, Value> =
                map.iter().map(|(k, v)| (k, sorted_keys(v))).collect();
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k.clone(), v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted_keys).collect()),
        other => other.clone(),
    }
}

/// Append the serialized structured payload as the LAST text block of a v2
/// result (MCP tools specification, Structured Content: "a tool that returns
/// structured content SHOULD also return the serialized JSON in a TextContent
/// block").
///
/// Why this exists: Claude Desktop hands the model only the
/// `content` text blocks and ignores `structuredContent`; Claude Code does the
/// reverse. With the compact line alone in the text block, every v2 read
/// (estate map, status, drains, help, journal, recall rows) reached Desktop as
/// a one-line completion sentence and nothing else. The serialized payload as
/// a trailing block gives a text-only client the whole answer while
/// `content[0]` keeps its compact line, hint and coaching block.
///
/// Runs as the last egress transform (position 40, after `report_withheld` at
/// 30) so the block reflects every earlier egress edit, including redaction.
/// Applied to refusals as well: their structured error is data a text-only
/// client needs. Sorted keys and no slash escaping match the Swift twin
/// (`AriaV2Envelope.appendStructuredText`). Idempotent: an identical trailing
/// block is not appended twice. A result without `structuredContent` or one
/// that cannot be serialized is returned unchanged.
pub fn append_structured_text(mut result: Value) -> Value {
    let Some(structured) = result.get("structuredContent") else { return result };
    let serialized = serving_lib::wire_json_to_string(&sorted_keys(structured));
    let Some(content) = result.get_mut("content").and_then(|c| c.as_array_mut()) else {
        return result;
    };
    if content
        .last()
        .and_then(|b| b.get("text"))
        .and_then(|t| t.as_str())
        == Some(serialized.as_str())
    {
        return result;
    }
    content.push(json!({ "type": "text", "text": serialized }));
    result
}
