//! A row operation applied during the incremental sync transaction.

use crate::predicate::StoragePredicate;
use crate::types::TypedValue;
use std::collections::BTreeMap;

/// A row operation to apply during the incremental sync transaction.
pub(super) enum RowOp {
    Upsert {
        table: String,
        primary_key: Vec<String>,
        values: BTreeMap<String, TypedValue>,
    },
    Delete {
        table: String,
        predicate: StoragePredicate,
    },
}
