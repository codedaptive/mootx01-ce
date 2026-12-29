//! serialized_storage_values_bytes and its one-row reading: the canonical serialized size, counted without allocating it.

use crate::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;

/// Count the canonical serialized row representation without allocating that
/// representation. This deliberately does not invoke DatabaseInventory or its
/// FNV diagnostic fold; the bytes are only a retained-copy budget.
pub(crate) fn serialized_storage_row_bytes(row: &StorageRow) -> usize {
    serialized_storage_values_bytes(&row.values)
}

pub(crate) fn serialized_storage_values_bytes(
    values: &BTreeMap<String, TypedValue>,
) -> usize {
    let mut total = 0usize;
    for (index, (name, value)) in values.iter().enumerate() {
        if index != 0 {
            total = total.saturating_add('\u{1f}'.len_utf8());
        }
        total = total
            .saturating_add(name.len())
            .saturating_add(1)
            .saturating_add(serialized_typed_value_bytes(value));
    }
    total
}

pub(super) fn serialized_typed_value_bytes(value: &TypedValue) -> usize {
    match value {
        TypedValue::Null => 1,
        TypedValue::Bool(_) => 3,
        TypedValue::Int(value) => 2 + signed_decimal_bytes(*value),
        TypedValue::Bitmap(value) => 2 + signed_decimal_bytes(*value),
        TypedValue::Float(_) => 18,
        TypedValue::Text(value) => 3 + decimal_bytes(value.len() as u64) + value.len(),
        TypedValue::Blob(value) => 3usize
            .saturating_add(decimal_bytes(value.len() as u64))
            .saturating_add(value.len().saturating_mul(2)),
        TypedValue::Uuid(_) => 38,
        TypedValue::Timestamp(value) => 2 + signed_decimal_bytes(*value),
        TypedValue::Json(value) => {
            let payload_bytes = if std::str::from_utf8(value).is_ok() {
                value.len()
            } else {
                value.len().saturating_mul(2)
            };
            3usize
                .saturating_add(decimal_bytes(value.len() as u64))
                .saturating_add(payload_bytes)
        }
        TypedValue::Hlc(value) => 2 + decimal_bytes(value.packed()),
        TypedValue::Fingerprint(_) => 66,
        TypedValue::Array(values) => {
            let payload = values.iter().enumerate().fold(0usize, |total, (index, value)| {
                total
                    .saturating_add(usize::from(index != 0))
                    .saturating_add(serialized_typed_value_bytes(value))
            });
            4usize.saturating_add(payload)
        }
    }
}

fn signed_decimal_bytes(value: i64) -> usize {
    if value < 0 {
        1 + decimal_bytes(value.unsigned_abs())
    } else {
        decimal_bytes(value as u64)
    }
}

fn decimal_bytes(mut value: u64) -> usize {
    let mut bytes = 1;
    while value >= 10 {
        value /= 10;
        bytes += 1;
    }
    bytes
}
