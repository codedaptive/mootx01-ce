// decode_lifetime_column.rs — decode_lifetime_column, the strict reader of a
// `lifetime_json` column.

use serde::Deserialize;

use super::super::grant::GrantLifetime;
use super::legacy_swift_form::{is_legacy_swift_form, legacy_wire_form};
use super::GrantStoreError;

/// The case names of the synthesized Swift lifetime form (see `LEGACY_SCOPE_KEYS`
/// in `decode_scope_column.rs`).
const LEGACY_LIFETIME_KEYS: [&str; 3] = ["permanent", "until", "decayWindow"];

/// Read a `lifetime_json` column; the refusals are those of
/// `decode_scope_column`. A numeric `until` deadline is this port's pre-1.17
/// form.
pub(crate) fn decode_lifetime_column(text: &str) -> Result<GrantLifetime, GrantStoreError> {
    let corrupt = |e: serde_json::Error| GrantStoreError::CorruptRow(format!("grants.lifetime_json cannot decode: {e}"));
    let value: serde_json::Value = serde_json::from_str(text).map_err(corrupt)?;
    let numeric_until = value.get("type").and_then(|t| t.as_str()) == Some("until")
        && value.get("deadline").is_some_and(|d| d.is_number());
    if numeric_until || is_legacy_swift_form(&value, &LEGACY_LIFETIME_KEYS) {
        return Err(legacy_wire_form("lifetime_json"));
    }
    GrantLifetime::deserialize(value).map_err(corrupt)
}
