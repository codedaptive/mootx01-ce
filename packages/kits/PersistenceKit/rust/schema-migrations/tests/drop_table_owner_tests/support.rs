use super::*;

pub(super) const OWNER_KIT: &str = "NotesOwnerKit";
pub(super) const DROPPING_KIT: &str = "NotesDroppingKit";
pub(super) const TABLE: &str = "shared_notes";

pub(super) const CREATE_SQLITE: &str =
    "CREATE TABLE \"shared_notes\" (\"id\" TEXT NOT NULL, \"note\" TEXT NOT NULL, PRIMARY KEY (\"id\"))";

pub(super) const FAILING_SQLITE: &str = "INSERT INTO \"shared_notes\" (\"no_such_column\") VALUES ('x')";


pub(super) fn seeded_id() -> Uuid {
    Uuid::from_u128(0x5eed_0000_0000_0000_0000_0000_0000_0001)
}

pub(super) fn seed_sqlite() -> String {
    format!(
        "INSERT INTO \"shared_notes\" (\"id\", \"note\") VALUES ('{}', 'seeded by a hop')",
        seeded_id()
    )
}


pub(super) fn insert_seeded_row_as_owner(storage: &dyn Storage) {
    storage
        .row_store()
        .insert(
            TABLE,
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(seeded_id())),
                ("note".to_string(), TypedValue::Text("inserted by the owner".to_string())),
            ]),
        )
        .expect("the owner inserts a shared_notes row while it is registered");
}

pub(super) fn assert_seeded_row_reads_typed(storage: &dyn Storage) {
    let rows = storage
        .row_store()
        .query(TABLE, None, &[], None, None)
        .expect("query shared_notes");
    assert_eq!(rows.len(), 1, "shared_notes holds the seeded row");
    assert_eq!(
        rows[0].values.get("id"),
        Some(&TypedValue::Uuid(seeded_id())),
        "shared_notes.id decodes as a uuid, so its declaration is still registered"
    );
}

pub(super) fn assert_table_absent(storage: &dyn Storage, table: &str) {
    assert!(
        storage.row_store().query(table, None, &[], None, None).is_err(),
        "{table} must not exist after the owner dropped it"
    );
}
