use super::REINDEX_MANIFEST_KEY;
use persistence_kit::{Column, Storage, StoragePredicate, StorageResult, TypedValue};

pub fn reindex_is_owed(storage: &dyn Storage) -> StorageResult<bool> {
    let flag = storage.row_store().query(
        "manifest",
        Some(&StoragePredicate::Eq(
            Column::new("manifest", "key"),
            TypedValue::Text(REINDEX_MANIFEST_KEY.to_string()),
        )),
        &[],
        Some(1),
        None,
    )?;
    Ok(match flag.first().and_then(|row| row.get("value")) {
        Some(TypedValue::Text(value)) => value == "1",
        Some(TypedValue::Int(value)) => *value != 0,
        _ => false,
    })
}
