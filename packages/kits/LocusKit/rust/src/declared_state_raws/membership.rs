use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

/// Storage form of [`contains`](super::contains): `column IN set`. The predicate is
/// evaluated on the stored raw, so it matches the raw-side test exactly.
pub(crate) fn membership(column: Column, set: &[i64]) -> StoragePredicate {
    StoragePredicate::In(column, set.iter().map(|&raw| TypedValue::Int(raw)).collect())
}
