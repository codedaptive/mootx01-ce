//! Finds the source drawer a derived row names. Rust stores drawer ids lowercase and
//! Swift uppercase (LOCUSKIT_SPEC § ID binding), so a derived row may name either.
//! UUID text is looked up in either case; other text matches as given.
use persistence_kit::*;

/// Every `drawers` row whose `id` is a spelling of `id`: exact first, then upper and
/// lower for UUID text, in that order.
pub(super) fn source_drawers(rows: &dyn RowStore, id: &str) -> StorageResult<Vec<StorageRow>> {
    let mut found = Vec::new();
    for spelling in locus_kit::id_binding::text_id_spellings(id) {
        found.extend(rows.query("drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers","id"),TypedValue::Text(spelling))),
            &[],None,None)?);
    }
    Ok(found)
}
