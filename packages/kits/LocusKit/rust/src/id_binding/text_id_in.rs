use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;

use super::{in_texts, texts_id_spellings};

/// The set lookup: `column` holds any of `texts`, each in any of its
/// [`text_id_spellings`](super::text_id_spellings).
pub fn text_id_in<S: AsRef<str>>(column: Column, texts: &[S]) -> StoragePredicate {
    in_texts(column, texts_id_spellings(texts))
}
