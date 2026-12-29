// legacy_swift_form.rs — recognising a pre-1.17 wire form and building its
// `LegacyWireForm` refusal; shared by the scope and lifetime column readers.

use super::{legacy_wire_form_fix_it, GrantStoreError};

pub(super) fn legacy_wire_form(column: &str) -> GrantStoreError {
    GrantStoreError::LegacyWireForm { column: column.to_string(), fix_it: legacy_wire_form_fix_it(column) }
}

/// Whether `value` is a pre-1.17 Swift row: an object with no `type` tag and
/// a single key from `legacy_keys`.
pub(super) fn is_legacy_swift_form(value: &serde_json::Value, legacy_keys: &[&str]) -> bool {
    value.as_object().is_some_and(|object| {
        !object.contains_key("type") && object.len() == 1
            && object.keys().next().is_some_and(|key| legacy_keys.contains(&key.as_str()))
    })
}
