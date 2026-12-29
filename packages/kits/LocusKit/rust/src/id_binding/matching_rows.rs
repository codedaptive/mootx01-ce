use persistence_kit::error::StorageResult;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::row_key_derivation::parse_uuid_text;
use persistence_kit::row_store::RowStore;
use persistence_kit::types::{Column, StorageRow, TypedValue};

use super::id_key;

/// Complete identity lookup for audited mutations. Case-insensitive LIKE only
/// nominates UUID candidates; complete-text verification rejects NUL-tail matches.
/// No row limit is applied: false candidates must not displace a real identity.
/// Non-UUID text is byte-exact, including malformed UUIDs and NUL suffixes.
pub(crate) fn matching_rows(
    rows: &dyn RowStore, table: &str, field: &str, text: &str, scope: Vec<StoragePredicate>,
) -> StorageResult<Vec<StorageRow>> {
    let column = Column::new(table, field);
    let candidate = match parse_uuid_text(text) {
        Some(id) => StoragePredicate::LikePattern(column, id.to_string(), None),
        None => StoragePredicate::Eq(column, TypedValue::Text(text.to_string())),
    };
    let key = id_key(text);
    Ok(rows.query(table, Some(&StoragePredicate::all(scope.into_iter().chain([candidate]).collect())),
        &[], None, None)?.into_iter().filter(|row| {
            matches!(row.get(field), Some(TypedValue::Text(stored)) if id_key(stored) == key)
        }).collect())
}
