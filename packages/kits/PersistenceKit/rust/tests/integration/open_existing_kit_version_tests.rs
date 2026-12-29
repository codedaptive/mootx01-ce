// codechi:test zit
use super::storage_layout_ledger_support::pg_at;
use crate::common::{sqlite_at::sqlite_at, ScratchDir, TestDatabase};
use crate::postgres_reset_estate::RESET_ESTATE;
use persistence_kit::{SchemaDeclaration, Storage, StorageError};

type Attach = fn(&dyn Storage, &SchemaDeclaration) -> Result<(), StorageError>;

fn check_kit_version_refusals(fresh: &dyn Fn(usize) -> Box<dyn Storage>) {
    let frozen = |stored_version: i32| -> Result<(), StorageError> {
        Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "legacy".into(),
            stored_version,
            declared_version: 3,
        })
    };
    let above = || -> Result<(), StorageError> { Err(StorageError::SchemaMismatch { expected: 3, actual: 4 }) };
    let rows: [(&str, Attach, &str, i32, Result<(), StorageError>); 6] = [
        ("open_existing below", |s, d| s.open_existing(d), "legacy", 2, frozen(2)),
        ("open_existing above", |s, d| s.open_existing(d), "legacy", 4, above()),
        ("open_existing no row", |s, d| s.open_existing(d), "other", 1, frozen(0)),
        ("for_upgrade below", |s, d| s.open_existing_for_upgrade(d), "legacy", 2, frozen(2)),
        ("for_upgrade above", |s, d| s.open_existing_for_upgrade(d), "legacy", 4, above()),
        ("for_upgrade no row", |s, d| s.open_existing_for_upgrade(d), "other", 1, frozen(0)),
    ];
    for (row, (case, attach, stamped_kit, stamped_version, expected)) in rows.into_iter().enumerate() {
        let storage = fresh(row);
        storage.open(&SchemaDeclaration::new(stamped_kit, stamped_version, vec![])).expect("stamp the kit");
        assert_eq!(attach(&*storage, &SchemaDeclaration::new("legacy", 3, vec![])), expected, "{case}");
        assert_eq!(storage.current_schema_version_for(stamped_kit), Ok(stamped_version), "{case}");
    }
}

#[test]
fn sqlite_open_existing_refuses_a_stored_kit_version_other_than_the_declared_one() {
    let dir = ScratchDir::new("sqlite_open_existing_kit_version");
    check_kit_version_refusals(&|row| Box::new(sqlite_at(&dir.file(&format!("estate{row}.sqlite")))));
}

#[test]
fn pg_open_existing_refuses_a_stored_kit_version_other_than_the_declared_one() {
    let Some(db) = TestDatabase::from_env("pg_open_existing_kit_version") else { return };
    check_kit_version_refusals(&|_| {
        postgres::Client::connect(db.url(), postgres::NoTls)
            .and_then(|mut admin| admin.batch_execute(RESET_ESTATE))
            .expect("reset the estate");
        Box::new(pg_at(db.url()))
    });
}
