// decode_scope_column.rs — decode_scope_column, the strict reader of a `scope_json` column.

use serde::Deserialize;

use super::super::grant::GrantScope;
use super::legacy_swift_form::{is_legacy_swift_form, legacy_wire_form};
use super::GrantStoreError;

/// The case names of the synthesized Swift form, the only keys a pre-1.17
/// Swift row has at its top level (`{"wing":{"_0":…}}`).
const LEGACY_SCOPE_KEYS: [&str; 5] = ["wholeEstate", "wing", "room", "latticeSubtree", "singleRow"];

/// Read a `scope_json` column in the type-tagged wire form. A pre-1.17
/// form refuses with `LegacyWireForm`; any other text that is not a grant scope
/// refuses with `CorruptRow`.
pub(crate) fn decode_scope_column(text: &str) -> Result<GrantScope, GrantStoreError> {
    let corrupt = |e: serde_json::Error| GrantStoreError::CorruptRow(format!("grants.scope_json cannot decode: {e}"));
    let value: serde_json::Value = serde_json::from_str(text).map_err(corrupt)?;
    if is_legacy_swift_form(&value, &LEGACY_SCOPE_KEYS) {
        return Err(legacy_wire_form("scope_json"));
    }
    GrantScope::deserialize(value).map_err(corrupt)
}
