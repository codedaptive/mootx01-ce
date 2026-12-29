//! keep_columns: cut a row to the columns a projected read names.

use crate::types::{StorageRow, TypedValue};
use std::collections::BTreeMap;

/// Cut `row` to exactly the keys named in `columns`. A named column the row
/// does not carry (a declared nullable column never written) is absent from
/// the result.
pub(super) fn keep_columns(row: StorageRow, columns: &[&str]) -> StorageRow {
    let mut kept: BTreeMap<String, TypedValue> = BTreeMap::new();
    for &c in columns {
        if let Some(v) = row.get(c) {
            kept.insert(c.to_string(), v.clone());
        }
    }
    StorageRow::new(kept)
}
