//! DirtyKey: the (table, primary-key values) pair that names one dirty row.

use crate::types::TypedValue;
use std::collections::BTreeMap;

// MARK: - DirtyKey

/// A (table, primary-key-values) pair that identifies exactly one row.
/// Ordering is (table, pk_encoded) — deterministic sync ordering.
///
/// Manual PartialOrd/Ord/Hash/PartialEq/Eq impls use only (table, pk_encoded)
/// because TypedValue does not implement Ord/Hash. pk_values is carried for the
/// re-scan predicate and is logically redundant with pk_encoded.
#[derive(Debug, Clone)]
pub struct DirtyKey {
    pub table: String,
    /// Canonically encoded PK: "col1=Debug(val1),col2=Debug(val2)" in column-name order.
    /// Stable equality and ordering; not human-readable but deterministic.
    pub pk_encoded: String,
    /// Raw PK column values for the re-scan predicate.
    pub pk_values: BTreeMap<String, TypedValue>,
}

impl PartialEq for DirtyKey {
    fn eq(&self, other: &Self) -> bool {
        self.table == other.table && self.pk_encoded == other.pk_encoded
    }
}

impl Eq for DirtyKey {}

impl std::hash::Hash for DirtyKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.table.hash(state);
        self.pk_encoded.hash(state);
    }
}

impl PartialOrd for DirtyKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DirtyKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.table, &self.pk_encoded).cmp(&(&other.table, &other.pk_encoded))
    }
}

impl DirtyKey {
    /// Construct a DirtyKey from the table name and PK column values.
    pub fn new(table: impl Into<String>, pk_values: BTreeMap<String, TypedValue>) -> Self {
        let table = table.into();
        let pk_encoded = pk_values
            .iter()
            .map(|(k, v)| format!("{}={:?}", k, v))
            .collect::<Vec<_>>()
            .join(",");
        DirtyKey {
            table,
            pk_encoded,
            pk_values,
        }
    }
}
