use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

/// Decode full-width stamp columns; an unreadable chunk stamp is covered when its source
/// has an erasure, while an unreadable erasure stamp is a structured operational failure.
pub(crate) fn row_stamp(values: &BTreeMap<String, TypedValue>) -> Option<HLC> {
    match (values.get("physical_time"), values.get("logical_count"), values.get("node_id")) {
        (Some(TypedValue::Int(physical)), Some(TypedValue::Int(logical)), Some(TypedValue::Int(node))) =>
            Some(HLC::new(*physical, i32::try_from(*logical).ok()?, i32::try_from(*node).ok()?)),
        _ => None,
    }
}
