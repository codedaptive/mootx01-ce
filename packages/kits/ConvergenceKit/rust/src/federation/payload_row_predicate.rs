use super::*;

/// Match transport UUID spellings and a validated non-UUID text payload key.
pub(super) fn payload_row_predicate(
    table: &str,
    column: &str,
    row_key: Uuid,
    primary_key: &TypedValue,
) -> StoragePredicate {
    let mut keys = vec![
        TypedValue::Uuid(row_key),
        TypedValue::Text(row_key.to_string()),
        TypedValue::Text(row_key.to_string().to_uppercase()),
    ];
    if let TypedValue::Text(text) = primary_key {
        if persistence_kit::parse_uuid_text(text).is_none() {
            keys.push(primary_key.clone());
        }
    }
    StoragePredicate::In(Column::new(table, column), keys)
}
