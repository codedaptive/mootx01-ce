//! `extract_key`: the one predicate shape the hot tier answers from cache.

use crate::predicate::StoragePredicate;
use crate::types::{RowKey, TypedValue};

/// Extract a `RowKey` UUID from `Eq(_, Uuid(key))` predicates.
/// Returns `None` for any other predicate shape.
///
/// A UUID-shaped `Text` key, and the two-spelling `In` id lookup LocusKit
/// builds, are deliberately not fast-pathed: two spellings of one UUID
/// (uppercase and lowercase text, distinct stored rows to the backend) derive
/// one `RowKey`, so a cache keyed that way could answer a lookup with the other
/// spelling's row.
pub(super) fn extract_key(predicate: Option<&StoragePredicate>) -> Option<RowKey> {
    match predicate {
        Some(StoragePredicate::Eq(_, TypedValue::Uuid(uuid))) => Some(*uuid),
        _ => None,
    }
}
