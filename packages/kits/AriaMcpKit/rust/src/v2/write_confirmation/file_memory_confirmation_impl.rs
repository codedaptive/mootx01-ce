//! The reply builder of `V2FileMemoryConfirmation`.
use serde_json::{json, Map, Value};

use super::json_fields::{object, sent};
use super::{V2FileMemoryConfirmation, V2WriteConfirmation};

impl V2FileMemoryConfirmation {
    /// `server` is the filed drawer: `memory_id`, `wing`, `room`, `sensitivity`
    /// (the stored tier) and `event_time` (the stored instant). Data keeps the
    /// minted id and each value the server defaulted because the caller
    /// omitted it: `placement.wing`, `sensitivity`, `event_time`. The room is
    /// the caller's `location`, so it never comes back. The text is exactly
    /// `filed memory <id>`, which moot-bridge, Mootx01-App and aria-mcp-server
    /// parse; a live grant adds nothing to it, since a grant never sets a
    /// filing's tier.
    pub fn file(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let filed = object(server);
        let memory_id = filed.get("memory_id").and_then(Value::as_str).unwrap_or("");
        let mut data = Map::new();
        data.insert("memory_id".into(), Value::String(memory_id.to_owned()));
        if let (false, Some(wing)) = (sent(arguments, "wing"), filed.get("wing")) {
            data.insert("placement".into(), json!({"wing": wing}));
        }
        if let (false, Some(tier)) = (sent(arguments, "sensitivity"), filed.get("sensitivity")) {
            data.insert("sensitivity".into(), tier.clone());
        }
        if let (false, Some(instant)) = (sent(arguments, "event_time"), filed.get("event_time")) {
            data.insert("event_time".into(), instant.clone());
        }
        V2WriteConfirmation::new(data, format!("filed memory {memory_id}"))
    }
}
