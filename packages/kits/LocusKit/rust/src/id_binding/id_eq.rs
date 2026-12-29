use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;
use uuid::Uuid;

use super::{id_spellings, in_texts};

/// The id lookup: `column` holds `id` in either stored spelling.
pub fn id_eq(column: Column, id: &Uuid) -> StoragePredicate {
    in_texts(column, id_spellings(id))
}
