//! canonical_row_encoding: the cross-port-stable encoding of one row.

use super::canonical_value_encoding;
use crate::types::StorageRow;
use std::collections::BTreeSet;

/// Canonical, cross-port-stable encoding of one row.
/// Columns sorted by name (BTreeMap order); excluded columns omitted.
pub fn canonical_row_encoding(row: &StorageRow, excluded: &BTreeSet<String>) -> String {
    row.values
        .iter()
        .filter(|(name, _)| !excluded.contains(*name))
        .map(|(name, value)| format!("{name}={}", canonical_value_encoding(value)))
        .collect::<Vec<_>>()
        .join("\u{1F}")
}
