use persistence_kit::types::StorageRow;

use super::{storage_id_text, text_id_spellings};

#[doc(hidden)]
pub fn preferred_row<'a>(rows: &'a [StorageRow], field: &str, text: &str) -> Option<&'a StorageRow> {
    text_id_spellings(text).iter().find_map(|spelling| rows.iter().find(|row| {
        storage_id_text(row.get(field)).is_some_and(|stored| stored == *spelling)
    }))
}
