use serde_json::{json, Value};

/// Append a second content text block carrying `{"id_map":{…}}` to a non-error
/// v2 result. Used by `moot_json_import` when `return_id_map=true`.
///
/// The structured data carries `id_map` only when the caller asked for it;
/// this second block serves text-only callers that cannot read
/// structuredContent.
///
/// Byte parity with Swift rests on two properties, both load-bearing:
/// the id_map is collected into a `BTreeMap` in `surface/vault_lifecycle_data.rs` before being
/// passed to `json!`, so keys serialize in sorted order regardless of
/// serde_json's `preserve_order` feature state (which IS on in this build
/// graph, making serde_json's Map an IndexMap — without the BTreeMap
/// collect the keys would be unsorted); and serde_json never escapes
/// forward slashes, matching Swift's `.withoutEscapingSlashes`.
///
/// Returns the result unchanged when `id_map` is absent from the data or the
/// map cannot be serialized. Both signal a data-contract violation, and the
/// receipt is still worth delivering without the second block.
pub fn append_id_map_block(mut result: Value, data: &Value) -> Value {
    // Re-check: never mutate an error result.
    if result.get("isError").and_then(|v| v.as_bool()) == Some(true) {
        return result;
    }
    let Some(id_map) = data.get("id_map") else { return result };
    let text = serving_lib::wire_json_to_string(&json!({ "id_map": id_map }));
    if let Some(content) = result.get_mut("content") {
        if let Some(arr) = content.as_array_mut() {
            arr.push(json!({ "type": "text", "text": text }));
        }
    }
    result
}
