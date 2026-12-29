//! The reply builders of `V2FactFilingConfirmation`.
use serde_json::{Map, Value};

use super::json_fields::{object, sent};
use super::{V2FactFilingConfirmation, V2WriteConfirmation};

impl V2FactFilingConfirmation {
    /// `moot_file_fact`. `server`: the filed fact's `fact_id`, `state` and
    /// `event_time`. Data keeps the minted id, the record's state, and
    /// `event_time` only when the caller sent none (the server chose it).
    pub fn file(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let filed = object(server);
        let mut data = Map::new();
        for key in ["fact_id", "state"] {
            if let Some(value) = filed.get(key) {
                data.insert(key.into(), value.clone());
            }
        }
        if let (false, Some(instant)) = (sent(arguments, "event_time"), filed.get("event_time")) {
            data.insert("event_time".into(), instant.clone());
        }
        V2WriteConfirmation::new(data, "Filed fact.")
    }

    /// `moot_retire_fact`: `{}` and `Retired fact.`
    pub fn retire(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Retired fact.")
    }

    /// `moot_review_fact`. `server`: the applied `decision` (`accept` or
    /// `decline`); the text names which.
    pub fn review(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let accepted = server.get("decision").and_then(Value::as_str) == Some("accept");
        V2WriteConfirmation::new(Map::new(), if accepted { "Accepted fact." } else { "Declined and retired fact." })
    }
}
