use super::*;

/// Parse one element of `data.memories` from a `moot_memory_get` body.
///
/// Shared by `estate_get` and `estate_get_batch` so both read the same keys:
/// `memory_id`, `placement.room` (the original location string, e.g.
/// `harness-import/slug/file.md`), `content`, and `state`
/// (`"active"` or `"superseded"`).
pub(super) fn parse_estate_record(item: &Value) -> Option<EstateRecord> {
    let id = item["memory_id"].as_str()?.to_string();
    let location = item.pointer("/placement/room")?.as_str()?.to_string();
    let content = item["content"].as_str().unwrap_or("").to_string();
    let is_superseded = item["state"].as_str() == Some("superseded");
    Some(EstateRecord { id, location, content, is_superseded })
}
