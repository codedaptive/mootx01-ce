//! The reply builders of `V2MemoryMutationConfirmation`.
use serde_json::{json, Map, Value};

use super::json_fields::{integer, object, sent};
use super::{V2MemoryMutationConfirmation, V2WriteConfirmation};

impl V2MemoryMutationConfirmation {
    /// `moot_update_memory`: `{}` and `Updated memory.`
    pub fn update(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Updated memory.")
    }

    /// `moot_withdraw_memory`: `{}` and `Withdrew memory.`
    pub fn withdraw(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Withdrew memory.")
    }

    /// `moot_confirm_memory`: `{}` and `Confirmed memory.`
    pub fn confirm(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Confirmed memory.")
    }

    /// `moot_move_memory`: `{}` on every lane. The placement is the caller's,
    /// or the memory's current wing, which the server keeps rather than chooses.
    pub fn move_memory(_arguments: &Value, _server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Map::new(), "Moved memory.")
    }

    /// `moot_erase_memory`. `server`: `outcome` (`tombstoned`,
    /// `tombstoned_partially`, `nothing_tombstoned`), `refused_sibling_memory_ids`,
    /// and the counts `skipped` (above the caller's unlock) and `not_exportable`,
    /// each 0 when absent. Data is the outcome and the refused siblings; the text
    /// counts what was kept or skipped, never naming a record.
    pub fn erase(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let outcome = object(server);
        let verdict = outcome.get("outcome").and_then(Value::as_str).unwrap_or("").to_owned();
        let refused_ids = outcome.get("refused_sibling_memory_ids").cloned().unwrap_or_else(|| json!([]));
        let refused = refused_ids.as_array().map_or(0, Vec::len);
        let text = erase_text(&verdict, refused, integer(&outcome, "skipped"), integer(&outcome, "not_exportable"));
        let mut data = Map::new();
        data.insert("outcome".into(), Value::String(verdict));
        data.insert("refused_sibling_memory_ids".into(), refused_ids);
        V2WriteConfirmation::new(data, text)
    }

    /// `moot_link_memories`. `server`: the minted `tunnel_id` and its
    /// `lifecycle`. The lifecycle comes back only when the caller omitted
    /// `proposed`; the text follows it.
    pub fn link(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let filed = object(server);
        let tunnel_id = filed.get("tunnel_id").and_then(Value::as_str).unwrap_or("");
        let mut data = Map::new();
        data.insert("tunnel_id".into(), Value::String(tunnel_id.to_owned()));
        if let (false, Some(lifecycle)) = (sent(arguments, "proposed"), filed.get("lifecycle")) {
            data.insert("lifecycle".into(), lifecycle.clone());
        }
        let text = if filed.get("lifecycle").and_then(Value::as_str) == Some("proposed") {
            format!("Proposed tunnel {tunnel_id}; review it with moot_review_tunnel.")
        } else {
            format!("Linked memories with tunnel {tunnel_id}.")
        };
        V2WriteConfirmation::new(data, text)
    }

    /// `moot_review_tunnel`. `server`: an endorsement's `new_endorser`,
    /// `distinct_endorsers` and `contested`; or an agent objection's `withdrawn`
    /// and `contested`; `reviewer` (`user` or `agent`) says whose verdict it
    /// was. A user verdict returns `{}`: its result follows from the decision.
    pub fn review(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let outcome = object(server);
        let pick = |keys: &[&str]| outcome.iter().filter(|(key, _)| keys.contains(&key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone())).collect::<Map<_, _>>();
        if arguments.get("decision").and_then(Value::as_str) == Some("endorse") {
            return V2WriteConfirmation::new(pick(&["new_endorser", "distinct_endorsers", "contested"]), "Endorsed tunnel.");
        }
        if outcome.get("reviewer").and_then(Value::as_str) == Some("user") {
            return V2WriteConfirmation::new(Map::new(), "Reviewed tunnel.");
        }
        V2WriteConfirmation::new(pick(&["withdrawn", "contested"]), "Recorded an objection to the tunnel.")
    }
}

/// The prose of a tombstone reply. The head follows the outcome; a record above
/// the caller's unlock, or not public to an exportable-only caller, is counted,
/// never named (LOCUSKIT_SPEC § B-8c).
fn erase_text(outcome: &str, refused: usize, skipped: i64, not_exportable: i64) -> String {
    let head = match outcome {
        "tombstoned" => return "Tombstoned memory.".to_owned(),
        "nothing_tombstoned" => "Tombstoned nothing for memory",
        _ => "Partially tombstoned memory",
    };
    let mut parts = vec![head.to_owned()];
    if refused > 0 {
        parts.push(format!("{refused} sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate"));
    }
    if skipped > 0 {
        parts.push(format!("{skipped} record(s) above the caller's unlock skipped"));
    }
    if not_exportable > 0 {
        parts.push(format!("{not_exportable} record(s) that are not public skipped"));
    }
    parts.join("; ") + "."
}
