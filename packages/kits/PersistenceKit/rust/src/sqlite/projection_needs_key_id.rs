//! Whether a projected read must also read the key-id column.

use super::*;

/// True when an explicit column projection of `table` reads a protected
/// column but omits `keyID`.
///
/// `decrypted_for_read` cannot open a sealed value without the row's key
/// identifier, so such a projection would hand back ciphertext bytes
/// where the caller expects text — silently, because `Blob` is a legal
/// `TypedValue` that a decoder reads as an absent string. The projected
/// query paths add `keyID` to the SELECT when this returns true, then
/// remove it from the row they return, leaving the caller's projection
/// contract unchanged.
///
/// False for an empty projection (that path falls back to `SELECT *`, so
/// `keyID` already rides along) and false on non-encrypting estates,
/// where nothing is sealed in the first place.
pub(crate) fn projection_needs_key_id(
    table: &str,
    columns: &[&str],
    config: &EstateEncryptionConfig,
) -> bool {
    if !config.uses_row_crypto() || columns.is_empty() {
        return false;
    }
    if columns.contains(&KEY_ID_COL) {
        return false;
    }
    let protected = protected_cols_for_table(table);
    columns.iter().any(|c| protected.contains(c))
}
