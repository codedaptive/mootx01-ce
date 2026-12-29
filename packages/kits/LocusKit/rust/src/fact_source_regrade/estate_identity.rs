use super::*;

/// The estate's manifest `estate_uuid`, parsed, with its raw text (the estate
/// clock the seam, the backfills and the store share is keyed on the raw
/// text). A missing or
/// malformed value refuses: a re-grade event must name its estate.
pub fn estate_identity(rows: &dyn RowStore) -> StorageResult<(uuid::Uuid, String)> {
    let raw = rows
        .query(
            "manifest",
            Some(&StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()))),
            &[],
            Some(1),
            None,
        )?
        .into_iter()
        .next()
        .map(|row| text(row.get("value")))
        .unwrap_or_default();
    uuid::Uuid::parse_str(&raw).map(|uuid| (uuid, raw)).map_err(|_| StorageError::ConstraintViolation {
        detail: "inbound re-grade: the estate has no readable estate_uuid".to_string(),
    })
}
