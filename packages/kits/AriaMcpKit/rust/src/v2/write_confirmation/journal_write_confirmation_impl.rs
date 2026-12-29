//! The reply builder of `V2JournalWriteConfirmation`.
use serde_json::{Map, Value};

use super::json_fields::{object, sent};
use super::{V2JournalWriteConfirmation, V2WriteConfirmation};

impl V2JournalWriteConfirmation {
    /// `server` is the stored entry: `agent_name`, `entry` and `written_at`.
    /// The writer identity is the server's; `written_at` comes back only when
    /// the caller sent no `entry_time`, because the server then chose it. The
    /// entry text is the caller's `content` and never comes back.
    pub fn write(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let stored = object(server);
        let mut data = Map::new();
        if let Some(agent_name) = stored.get("agent_name") {
            data.insert("agent_name".into(), agent_name.clone());
        }
        if let (false, Some(instant)) = (sent(arguments, "entry_time"), stored.get("written_at")) {
            data.insert("written_at".into(), instant.clone());
        }
        V2WriteConfirmation::new(data, "Wrote journal entry.")
    }
}
