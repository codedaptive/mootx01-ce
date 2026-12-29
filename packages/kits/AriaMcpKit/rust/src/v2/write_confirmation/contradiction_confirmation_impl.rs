//! The reply builders of `V2ContradictionConfirmation`.
use serde_json::{Map, Value};

use super::json_fields::object;
use super::{V2ContradictionConfirmation, V2WriteConfirmation};

impl V2ContradictionConfirmation {
    /// `moot_hunt_contradictions`. `server`: the hunt's `analysis_ref`,
    /// `expires_at` and `candidates`. A hunt is an analysis, so all of it comes
    /// back; the text counts the candidates.
    pub fn hunt(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let count = server.get("candidates").and_then(Value::as_array).map_or(0, Vec::len);
        V2WriteConfirmation { data: server.clone(), text: format!("Found {count} contradiction candidates.") }
    }

    /// `moot_propose_contradictions`. `server`: `analysis_ref`, `expires_at`,
    /// and `candidates` rows of `candidate_id` and `status`, with `tunnel_id`
    /// and `lifecycle` when a tunnel was created or exists. Data is the expiry
    /// and the rows without `candidate_id`, in `candidate_ids` order: the
    /// caller joins rows to its ids by position.
    pub fn propose(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let result = object(server);
        let mut data = Map::new();
        if let Some(expires_at) = result.get("expires_at") {
            data.insert("expires_at".into(), expires_at.clone());
        }
        let rows = result.get("candidates").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let candidates = rows.iter().map(|row| {
            let mut kept = object(row);
            kept.remove("candidate_id");
            Value::Object(kept)
        });
        data.insert("candidates".into(), Value::Array(candidates.collect()));
        V2WriteConfirmation::new(data, "Recorded selected contradiction proposals.")
    }
}
