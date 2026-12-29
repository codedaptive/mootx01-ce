//! Over 150 lines: verify_item and the three pure readers only it calls are kept together, so the readers stay private.

use super::{PalaceItemJobPayload, PalacePump};
use crate::mcp_stdio_client::McpStdioClient;
use crate::palace_pump_mapping;
use crate::palace_response_parsing;

impl PalacePump {
    /// Verify one written item by reading it back with the noun's own MemPalace
    /// read tool. Any error or mismatch returns false.
    pub(super) fn verify_item(
        &self,
        client: &mut McpStdioClient,
        payload: &PalaceItemJobPayload,
        assigned_id: &str,
    ) -> bool {
        use crate::palace_item::PalaceNoun;
        let args = &payload.call.arguments;
        match payload.noun {
            PalaceNoun::Drawer => {
                let fetch = match client.call_tool(
                    palace_pump_mapping::GET_DRAWER_TOOL,
                    serde_json::json!({ "drawer_id": assigned_id }),
                ) {
                    Ok(r) => r,
                    Err(_) => return false,
                };
                let fetched = match palace_response_parsing::parse_get_drawer(&fetch.text_blocks) {
                    Ok(f) => f,
                    Err(_) => return false,
                };
                if fetched.drawer_id != assigned_id {
                    return false;
                }
                crate::palace_payload_envelope::decode_fields(&fetched.content)
                    .map(|d| d.body == payload.body)
                    .unwrap_or(false)
            }
            PalaceNoun::Tunnel => {
                let mut q = serde_json::Map::new();
                if let Some(w) = args.get("source_wing").and_then(|v| v.as_str()) {
                    q.insert("wing".to_owned(), serde_json::Value::String(w.to_owned()));
                }
                let result = match client
                    .call_tool("mempalace_list_tunnels", serde_json::Value::Object(q))
                {
                    Ok(r) => r,
                    Err(_) => return false,
                };
                any_array_contains(&result.text_blocks, "id", assigned_id)
            }
            PalaceNoun::KgFact => {
                let subject = args.get("subject").and_then(|v| v.as_str()).unwrap_or("");
                let predicate = args.get("predicate").and_then(|v| v.as_str()).unwrap_or("");
                let object = args.get("object").and_then(|v| v.as_str()).unwrap_or("");
                let normalized = predicate.to_lowercase().replace(' ', "_");
                let result = match client.call_tool(
                    "mempalace_kg_query",
                    serde_json::json!({ "entity": subject }),
                ) {
                    Ok(r) => r,
                    Err(_) => return false,
                };
                facts_contain(&result.text_blocks, &normalized, object)
            }
            PalaceNoun::DiaryEntry => {
                let agent = args.get("agent_name").and_then(|v| v.as_str()).unwrap_or("");
                let result = match client.call_tool(
                    "mempalace_diary_read",
                    serde_json::json!({ "agent_name": agent }),
                ) {
                    Ok(r) => r,
                    Err(_) => return false,
                };
                diary_contains(&result.text_blocks, &payload.body)
            }
        }
    }
}

// --- verify response readers (pure) ---

/// True when any JSON object in a text block's array-valued members (or a bare
/// array block) carries `key == value`. Used for tunnel list-verify.
fn any_array_contains(text_blocks: &[String], key: &str, value: &str) -> bool {
    for block in text_blocks {
        let parsed: serde_json::Value = match serde_json::from_str(block) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(arr) = parsed.as_array() {
            if arr
                .iter()
                .any(|o| o.get(key).and_then(|v| v.as_str()) == Some(value))
            {
                return true;
            }
        } else if let Some(obj) = parsed.as_object() {
            for member in obj.values() {
                if let Some(arr) = member.as_array() {
                    if arr
                        .iter()
                        .any(|o| o.get(key).and_then(|v| v.as_str()) == Some(value))
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// True when the `facts` array in a kg_query response carries a fact with the
/// given (normalized) predicate and clean object.
fn facts_contain(text_blocks: &[String], predicate: &str, object: &str) -> bool {
    for block in text_blocks {
        let parsed: serde_json::Value = match serde_json::from_str(block) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(facts) = parsed.get("facts").and_then(|f| f.as_array()) {
            if facts.iter().any(|f| {
                f.get("predicate").and_then(|v| v.as_str()) == Some(predicate)
                    && f.get("object").and_then(|v| v.as_str()) == Some(object)
            }) {
                return true;
            }
        }
    }
    false
}

/// True when the `entries` array in a diary_read response carries an entry
/// whose content (envelope stripped) equals `body`.
fn diary_contains(text_blocks: &[String], body: &str) -> bool {
    for block in text_blocks {
        let parsed: serde_json::Value = match serde_json::from_str(block) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if let Some(entries) = parsed.get("entries").and_then(|e| e.as_array()) {
            for entry in entries {
                if let Some(content) = entry.get("content").and_then(|v| v.as_str()) {
                    if crate::palace_payload_envelope::decode_fields(content)
                        .map(|d| d.body == body)
                        .unwrap_or(false)
                    {
                        return true;
                    }
                }
            }
        }
    }
    false
}
