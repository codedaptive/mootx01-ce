use super::*;

/// The `erasure_ledger` key a peer's erase is recorded under, read from `v`: an
/// inbound erase marker's `id` as sent, or the stored `id` of a gone row a peer's
/// `delete_sync` removes. A text `id` is the key as it stands (the guard looks it
/// up under every spelling, as it does the local expunge's); a `Uuid` value is
/// keyed as the uppercase text storage binds it as
/// ([`crate::drawer_fingerprint::uuid_text`], the first of
/// [`drawer_id_spellings`]' forms). Any other type is refused before anything is
/// written with `StorageError::TypeMismatch { column: "id", expected:
/// ColumnType::Text, actual: <type> }`, naming the type, never the value. An erase
/// whose id cannot be ledgered would land with no record and be undone by the next
/// tombstone and pre-erase copy, so it is refused instead.
pub(super) fn ledger_id(v: &BTreeMap<String, TypedValue>) -> StorageResult<String> {
    match v.get("id") {
        Some(TypedValue::Text(text)) => Ok(text.clone()),
        Some(TypedValue::Uuid(uuid)) => Ok(crate::drawer_fingerprint::uuid_text(uuid)),
        other => Err(StorageError::TypeMismatch {
            column: "id".into(),
            expected: ColumnType::Text,
            actual: other.map_or("absent", |value| value.type_description()).into(),
        }),
    }
}
