use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

/// A bound list already expanded by [`texts_id_spellings`](super::texts_id_spellings), without expanding
/// again after chunking: the chunk's size is its statement's bound-value count.
pub(crate) fn in_texts(column: Column, spellings: Vec<String>) -> StoragePredicate {
    StoragePredicate::In(column, spellings.into_iter().map(TypedValue::Text).collect())
}
