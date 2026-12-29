//! A `row_id` value decoded to a `RowKey`.

use super::*;

/// Decode a keyless row's identity without minting or deriving other text.
pub(super) fn decoded_row_id(value: Option<&TypedValue>) -> Option<RowKey> {
    match value {
        Some(TypedValue::Uuid(key)) => Some(*key),
        Some(TypedValue::Text(text)) => crate::row_key_derivation::parse_uuid_text(text),
        _ => None,
    }
}
