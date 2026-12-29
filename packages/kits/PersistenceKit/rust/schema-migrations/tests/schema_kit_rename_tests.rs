
#[path = "../../tests/schema_kit_rename_tests/support.rs"]
mod support;
#[path = "../../tests/schema_kit_rename_tests/support_layouts.rs"]
mod support_layouts;
#[path = "../../tests/schema_kit_rename_tests/support_renames.rs"]
mod support_renames;
#[path = "../../tests/schema_kit_rename_tests/support_hops.rs"]
mod support_hops;
#[path = "../../tests/schema_kit_rename_tests/support_records.rs"]
mod support_records;
#[path = "../../tests/schema_kit_rename_tests/support_hop_targets.rs"]
mod support_hop_targets;
#[path = "../../tests/schema_kit_rename_tests/support_hop_asserts.rs"]
mod support_hop_asserts;
mod ledger;
mod s23_ownership;
mod s50_declarations;
mod s59_refused_migrate;
mod s88_first_hop;
mod s89_later_hop;
mod s23_missing_and_conflict;

use persistence_kit::{BackendConfiguration, SchemaDeclaration, SqliteStorage, Storage, StorageError};

fn assert_refused_then_seed_row(storage: &SqliteStorage, target: &SchemaDeclaration) {
    let BackendConfiguration::Sqlite { path, .. } = &storage.configuration().backend else {
        panic!("expected SQLite fixture");
    };
    let observer = crate::support::sqlite_raw(path);
    let before = crate::sqlite_layout_support::sqlite_snapshot(&observer);
    assert_eq!(crate::admitted::sqlite(storage, target), Err(StorageError::FrozenSchemaRequiresMigration {
        kit_id: target.kit_id.clone(),
        stored_version: 0,
        declared_version: target.version,
    }));
    assert_eq!(crate::sqlite_layout_support::sqlite_snapshot(&observer), before);
    storage.open(&SchemaDeclaration::new(target.kit_id.clone(), 1, vec![])).unwrap();
    assert_eq!(storage.current_schema_version_for(&target.kit_id), Ok(1));
}
