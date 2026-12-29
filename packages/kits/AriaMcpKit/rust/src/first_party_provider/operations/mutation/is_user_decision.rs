//! `is_user_decision`: whether a mutation is one of the user's decisions.

use serde_json::{Map, Value};

/// Whether the call `name` with `arguments` is one of the user's decisions:
/// every tunnel review, confirm, and an update whose `mutation` is exactly
/// `accept` or `confirm`. A manager session makes them as the trusted user,
/// and a restrictive recall policy refuses them (`executor::admit`).
pub(in crate::first_party_provider) fn is_user_decision(name: &str, arguments: &Map<String, Value>) -> bool {
    match name {
        "moot_review_tunnel" | "moot_confirm_memory" => true,
        "moot_update_memory" => matches!(arguments.get("mutation").and_then(Value::as_str), Some("accept" | "confirm")),
        _ => false,
    }
}
