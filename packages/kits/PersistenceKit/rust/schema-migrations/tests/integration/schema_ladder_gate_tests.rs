// codechi:test zit
use crate::common::TestDatabase;
use crate::support::{pg_at, sqlite_at, ScratchDir};
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::{migrate_schema, SchemaMigrationError};

fn refuses_unadmitted_and_leaves_the_store_new(storage: &dyn Storage) {
    let schema = SchemaDeclaration::new("k", 1, vec![]);
    assert!(matches!(migrate_schema(storage, &schema, None), Err(SchemaMigrationError::NotAdmitted(_))));
    assert_eq!(storage.has_no_tables(), Ok(true));
}

#[test]
fn sqlite_schema_requires_admission() {
    let dir = ScratchDir::new("schema_ladder_gate");
    let path = dir.file();
    std::fs::File::create(&path).expect("an empty SQLite file");
    refuses_unadmitted_and_leaves_the_store_new(&sqlite_at(&path));
}

#[test]
fn postgres_schema_requires_admission() {
    let Some(db) = TestDatabase::from_env("pg_admission") else { return };
    refuses_unadmitted_and_leaves_the_store_new(&pg_at(db.url()));
}
