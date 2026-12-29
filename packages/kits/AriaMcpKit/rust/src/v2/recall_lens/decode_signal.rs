//! Decodes `moot_recall_shaped`'s explicit `signal` object.
use genius_locus_kit::signal_read::{SignalKind, SignalScope, SignalSelector};

use serving_lib::JsonValue;
use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

pub(super) fn decode_signal(value: &JsonValue) -> V2DecodeResult<SignalSelector> {
    let object = value.as_object()
        .ok_or_else(|| V2InvalidArgument::new("$.signal", "Argument 'signal' must be an object."))?;
    if let Some(unknown) = object.keys().find(|key| !["kind", "model", "scope"].contains(&key.as_str())) {
        return Err(V2InvalidArgument::new(
            crate::v2::codec::json_path_member(unknown, "$.signal"),
            format!("Unknown signal field '{}'.", crate::v2::codec::echo(unknown)),
        ));
    }
    let kind = match object.get("kind").and_then(JsonValue::as_str) {
        Some("dense") => SignalKind::Dense,
        Some("centroid") => SignalKind::Centroid,
        Some("topic") => SignalKind::Topic,
        Some("lexicon") => SignalKind::Lexicon,
        _ => return Err(V2InvalidArgument::new("$.signal.kind", "Signal kind must be dense, centroid, topic or lexicon.")),
    };
    let model = object.get("model").and_then(JsonValue::as_str)
        .filter(|model| !model.trim().is_empty())
        .ok_or_else(|| V2InvalidArgument::new("$.signal.model", "Signal model must be a nonempty string."))?;
    let scope = object.get("scope").and_then(JsonValue::as_object)
        .filter(|scope| scope.len() == 1)
        .ok_or_else(|| V2InvalidArgument::new("$.signal.scope", "Signal scope requires exactly one of estate, wing or room."))?;
    let scope = match scope.iter().next() {
        Some((key, JsonValue::Bool(true))) if key == "estate" => SignalScope::Estate,
        Some((key, JsonValue::String(id))) if key == "wing" && !id.trim().is_empty() => SignalScope::Wing(id.clone()),
        Some((key, JsonValue::String(id))) if key == "room" && !id.trim().is_empty() => SignalScope::Room(id.clone()),
        _ => return Err(V2InvalidArgument::new("$.signal.scope", "Use {estate:true}, {wing:<name-or-id>} or {room:<name-or-id>}.")),
    };
    Ok(SignalSelector { kind, model: model.to_owned(), scope })
}
