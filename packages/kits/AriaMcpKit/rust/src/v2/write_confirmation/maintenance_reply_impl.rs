//! The reindex reply builder of `V2MaintenanceReply`, and the receipt filter
//! and receipt text the import replies share.
use serde_json::{Map, Value};

use super::json_fields::{integer, object, sent};
use super::{V2MaintenanceReply, V2WriteConfirmation};

impl V2MaintenanceReply {
    /// `moot_reindex`: `{state, maintenance}`, the maintenance receipt without
    /// the `scope` and `lanes` the call sent. The text is the receipt's.
    pub fn reindex(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut data = object(server);
        let text = Self::text(data.get("maintenance"));
        if let Some(maintenance) = data.get_mut("maintenance") {
            *maintenance = Self::receipt(maintenance, arguments, &["scope", "lanes"]);
        }
        V2WriteConfirmation::new(data, text)
    }

    /// The receipt without each key of `echoes` the call sent as an argument.
    pub(crate) fn receipt(maintenance: &Value, arguments: &Value, echoes: &[&str]) -> Value {
        let mut kept: Map<String, Value> = object(maintenance);
        kept.retain(|key, _| !(echoes.contains(&key.as_str()) && sent(arguments, key)));
        Value::Object(kept)
    }

    /// The receipt's counts as one sentence, and whether wing LSA is off
    /// (`lsa_lane: disabled`).
    pub(crate) fn text(maintenance: Option<&Value>) -> String {
        let receipt = maintenance.map(object).unwrap_or_default();
        let count = |key| integer(&receipt, key);
        let lsa = if receipt.get("lsa_lane").and_then(Value::as_str) == Some("disabled") { " Wing LSA is disabled." } else { "" };
        format!(
            "Rebuilt {} dense wings and {} lexicons; topics rebuilt in {} rooms, owed in {}.{lsa}",
            count("rebuilt_wing_count"), count("lexicon_wing_count"),
            count("topic_room_count"), count("owed_topic_room_count"),
        )
    }
}
