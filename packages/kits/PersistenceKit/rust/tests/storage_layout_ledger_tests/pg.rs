use crate::common::TestDatabase;
use persistence_kit::Storage;
use super::support::*;

#[test]
fn pg_old_layout_is_refused_by_open_existing_and_unchanged() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_refused") else { return };
    pg_old_layout(db.url());
    let before = pg_state(db.url());
    assert_eq!(pg_at(db.url()).open_existing(&kit()), Err(layout_refusal_at_zero()));
    assert_eq!(pg_state(db.url()), before, "the store is unchanged");
}

#[test]
fn pg_migrate_refuses_an_old_layout_and_changes_nothing() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_migrate_refused") else { return };
    pg_old_layout(db.url());
    let storage = pg_at(db.url());
    for at_zero in [false, true] {
        if at_zero {
            pg_client(db.url()).batch_execute(
                r#"INSERT INTO "moot"."_storagekit_meta" VALUES ('schema_version:persistence-kit-layout', '0')"#,
            ).unwrap();
        }
        let before = pg_state(db.url());
        assert_eq!(storage.migrate(&kit()), Err(layout_refusal_at_zero()));
        assert_eq!(pg_state(db.url()), before, "the store is unchanged");
    }
}

#[test]
fn pg_migrate_on_a_new_store_stamps_the_layout() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_new") else { return };
    let storage = pg_at(db.url());
    storage.migrate(&kit()).expect("migrate");
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

#[test]
fn pg_migrated_layout_opens_existing_without_a_write() {
    let Some(db) = TestDatabase::from_env("pg_storage_layout_reopen") else { return };
    let writer = pg_at(db.url());
    writer.migrate(&kit()).expect("migrate");
    let before = pg_state(db.url());
    assert_eq!(pg_at(db.url()).open_existing(&kit()), Ok(()));
    assert_eq!(pg_state(db.url()), before, "open_existing writes nothing");
}
