use super::pg_layout_snapshot::pg_snapshot;
use super::storage_layout_ledger_support::*;
use crate::common::TestDatabase;
use persistence_kit::{Storage, StorageError};
use persistence_kit::schema::SchemaDeclaration;

#[test]
fn open_refuses_an_old_layout_and_writes_nothing() {
    let Some(db) = TestDatabase::from_env("pg_layout_open_old") else { return };
    pg_old_layout(db.url());
    let storage = pg_at(db.url());
    for zero in [false, true] {
        if zero {
            pg_client(db.url()).batch_execute("INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')").unwrap();
        }
        let before = pg_snapshot(db.url());
        let expected = Err(layout_refusal_at_zero());
        assert_eq!(storage.open(&kit()), expected);
        assert_eq!(pg_snapshot(db.url()), before);
        assert_eq!(storage.open_existing(&kit()), expected);
        assert_eq!(storage.migrate(&kit()), expected);
        assert_eq!(pg_snapshot(db.url()), before);
    }
}

#[test]
fn attach_old_layout_without_writing() {
    let Some(db) = TestDatabase::from_env("pg_layout_attach") else { return };
    pg_old_layout(db.url());
    pg_client(db.url()).batch_execute(
        "CREATE TABLE moot.legacy (id UUID NOT NULL PRIMARY KEY);
         INSERT INTO moot.legacy VALUES ('00000000-0000-0000-0000-00000000002a');",
    ).unwrap();
    for zero in [false, true] {
        let storage = pg_at(db.url());
        if zero {
            pg_client(db.url()).batch_execute("INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')").unwrap();
        }
        let before = pg_snapshot(db.url());
        assert_attach_reads_legacy_row(&storage);
        let rows = pg_rows(db.url(), "SELECT key, value FROM moot._storagekit_meta WHERE key='schema_version:persistence-kit-layout'");
        let expected = if zero { vec![("schema_version:persistence-kit-layout".into(), "0".into())] } else { vec![] };
        assert_eq!(rows, expected);
        assert_eq!(pg_snapshot(db.url()), before);
    }
}

#[test]
fn attach_refuses_frozen_schema_without_writing() {
    let Some(db) = TestDatabase::from_env("pg_layout_attach_frozen") else { return };
    pg_old_layout(db.url());
    let storage = pg_at(db.url());
    for layout in ["absent", "zero", "no-ledger"] {
        if layout == "zero" {
            pg_client(db.url()).batch_execute("INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')").unwrap();
        } else if layout == "no-ledger" {
            pg_client(db.url()).batch_execute("DROP TABLE moot._storagekit_meta").unwrap();
        }
        let before = pg_snapshot(db.url());
        let schema = SchemaDeclaration::new("k", if layout == "no-ledger" { 1 } else { 2 }, vec![]);
        let (stored_version, declared_version) = if layout == "no-ledger" { (0, 1) } else { (1, 2) };
        assert_eq!(storage.open_existing_for_upgrade(&schema), Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "k".into(),
            stored_version,
            declared_version,
        }), "layout={layout}");
        assert_eq!(pg_snapshot(db.url()), before);
    }
}

#[test]
fn new_estate_beside_another_schemas_tables_is_new() {
    let Some(db) = TestDatabase::from_env("pg_layout_neighbour") else { return };
    pg_client(db.url()).batch_execute("CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE public.unrelated(id int)").unwrap();
    let storage = pg_at(db.url());
    assert_eq!(storage.has_no_tables(), Ok(true));
    storage.open(&kit()).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

#[test]
fn not_a_persistence_kit_store_is_refused_and_not_stamped() {
    let Some(db) = TestDatabase::from_env("pg_layout_foreign") else { return };
    pg_client(db.url()).batch_execute("CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.unrelated(id int); INSERT INTO moot.unrelated VALUES(42)").unwrap();
    let storage = pg_at(db.url());
    let before = pg_snapshot(db.url());
    let expected = persistence_kit::error::StorageError::NotAPersistenceKitStore { location: "schema moot".into() };
    assert_eq!(expected.to_string(), "not a PersistenceKit store: schema moot holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written");
    for result in [storage.open(&kit()), storage.migrate(&kit())] {
        assert_eq!(result, Err(expected.clone()));
    }
    assert_eq!(pg_snapshot(db.url()), before);
}

#[test]
fn public_ledger_does_not_identify_a_store_in_moot() {
    let Some(db) = TestDatabase::from_env("pg_layout_public_ledger") else { return };
    let mut raw = pg_client(db.url());
    raw.batch_execute(
        "CREATE SCHEMA IF NOT EXISTS moot;
         CREATE TABLE moot.unrelated(id int);
         CREATE TABLE public._storagekit_meta(key text PRIMARY KEY, value text NOT NULL);
         INSERT INTO public._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '1')",
    ).unwrap();
    let storage = pg_at(db.url());
    let before = pg_snapshot(db.url());
    let refusal = Err(persistence_kit::StorageError::NotAPersistenceKitStore { location: "schema moot".into() });
    assert_eq!(storage.open(&kit()), refusal);
    assert_eq!(pg_snapshot(db.url()), before);
    assert!(raw.query_one("SELECT to_regclass('moot._storagekit_meta') IS NULL", &[]).unwrap().get::<_, bool>(0));
}

#[test]
fn estate_id_schema_blocks_creation_only_while_it_holds_a_relation() {
    let Some(db) = TestDatabase::from_env("pg_estate_id_refusal") else { return };
    pg_client(db.url()).batch_execute(
        "CREATE SCHEMA pk_0123456789abcdef0123456789abcdef;
         CREATE TABLE pk_0123456789abcdef0123456789abcdef.items (id int)",
    ).unwrap();
    let storage = pg_at(db.url());
    assert_eq!(storage.open(&kit()), Err(layout_refusal_at_zero()));
    assert_eq!(storage.migrate(&kit()), Err(layout_refusal_at_zero()));
    assert_eq!(storage.has_no_tables(), Ok(true));
    pg_client(db.url()).batch_execute("DROP TABLE pk_0123456789abcdef0123456789abcdef.items").unwrap();
    assert_eq!(storage.open(&kit()), Ok(()));
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}
