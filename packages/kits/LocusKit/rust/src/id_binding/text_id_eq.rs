use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;

use super::{in_texts, text_id_spellings};

/// The id lookup for an id held as text: `column` holds the exact `text` or,
/// for a UUID, its all-uppercase or all-lowercase form.
pub fn text_id_eq(column: Column, text: &str) -> StoragePredicate {
    in_texts(column, text_id_spellings(text))
}
