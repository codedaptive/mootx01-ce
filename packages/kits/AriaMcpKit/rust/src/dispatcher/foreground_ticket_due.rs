//! `foreground_ticket_due`: whether a request holds the foreground gate.

use serving_lib::JsonValue;

pub(crate) fn foreground_ticket_due(method: &str, params: Option<&JsonValue>) -> bool {
    method == "tools/call"
        && !matches!(
            params.and_then(|p| p.as_object()).and_then(|o| o.get("name")).and_then(JsonValue::as_str),
            Some("moot_dream" | "moot_reindex")
        )
}
