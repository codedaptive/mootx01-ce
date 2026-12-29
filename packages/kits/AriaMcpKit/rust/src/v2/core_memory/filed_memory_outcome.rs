use serde_json::{json, Value};

use crate::v2::codec::canonical_uuid;

use super::{V2FiledMemory, V2Sensitivity};

/// A filing's lower outcome in the shape `V2FileMemoryConfirmation::file`
/// reads: `memory_id`, `wing`, `room`, and the stored drawer's `sensitivity`
/// and `event_time` (as the service read them off the captured drawer).
pub(super) fn filed_memory_outcome(filed: &V2FiledMemory) -> Value {
    json!({
        "memory_id": canonical_uuid(filed.memory_id),
        "wing": filed.placement.wing,
        "room": filed.placement.room,
        "sensitivity": tier_name(filed.sensitivity),
        "event_time": crate::result_composer::iso8601_flex(filed.event_time_millis),
    })
}

fn tier_name(tier: V2Sensitivity) -> &'static str {
    match tier {
        V2Sensitivity::Normal => "normal",
        V2Sensitivity::Elevated => "elevated",
        V2Sensitivity::Restricted => "restricted",
        V2Sensitivity::Secret => "secret",
    }
}
