// codechi:test zit

use super::*;
use crate::schema::{ColumnDeclaration, Migration, SchemaOperation};
use crate::test_scratch::{ScratchDir, Scratched};

const KIT: &str = "Kit";

struct Declarations {
    primary: Option<(String, i32)>,
    tables: Vec<String>,
    indices: Vec<String>,
    owners: BTreeMap<String, String>,
}

fn declarations(storage: &SqliteStorage) -> Declarations {
    let inner = storage.inner.lock().unwrap();
    let schema = inner.schema.as_ref();
    Declarations {
        primary: schema.map(|s| (s.kit_id.clone(), s.version)),
        tables: schema.map_or_else(Vec::new, |s| {
            s.tables.iter().map(|t| format!("{t:?}")).collect()
        }),
        indices: schema.map_or_else(Vec::new, |s| {
            s.indices.iter().map(|i| format!("{i:?}")).collect()
        }),
        owners: inner.table_kit_ids.clone(),
    }
}

fn assert_restored(before: &Declarations, after: &Declarations) {
    assert_eq!(
        after.primary, before.primary,
        "inner.schema: the registered primary schema must be restored"
    );
    assert_eq!(
        after.tables, before.tables,
        "inner.schema.tables must be restored to the tables the level began with"
    );
    assert_eq!(
        after.indices, before.indices,
        "inner.schema.indices must be restored to the indices the level began with"
    );
    assert_eq!(
        after.owners, before.owners,
        "inner.table_kit_ids must be restored to the owners the level began with"
    );
}

fn fresh_storage(tag: &str) -> Scratched<SqliteStorage> {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .expect("sqlite storage");
    Scratched::new(storage, dir)
}

fn deliberate_rollback() -> StorageError {
    StorageError::BackendError {
        underlying: "deliberate rollback in a declaration rollback test".to_string(),
    }
}

fn drawers() -> TableDeclaration {
    TableDeclaration::new("drawers", vec![ColumnDeclaration::uuid("id")], vec!["id".to_string()])
}

fn nodes() -> TableDeclaration {
    TableDeclaration::new("nodes", vec![ColumnDeclaration::uuid("id")], vec!["id".to_string()])
}

fn drawers_id_index() -> IndexDeclaration {
    IndexDeclaration::new("drawers_id_idx", "drawers", vec!["id".to_string()])
}

#[test]
fn sqlite_index_ddl_ignores_collation() {
    let index = IndexDeclaration::new(
        "idx_items_mixed",
        "items",
        vec!["label".into(), "number".into(), "generated_label".into()],
    ).with_collation(crate::schema::IndexCollation::ByteOrder);
    let sql = create_index_sql(&index).unwrap();
    assert_eq!(sql, "CREATE INDEX IF NOT EXISTS \"idx_items_mixed\" ON \"items\" (\"label\", \"number\", \"generated_label\")");
    assert!(!sql.contains("COLLATE"));
}

fn base_layout() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![drawers(), nodes()]).with_indices(vec![drawers_id_index()])
}

#[test]
fn sqlite_rolled_back_migrate_on_fresh_storage_restores_no_registered_schema() {
    let storage = fresh_storage("pk_s50_fresh");
    let before = declarations(&storage);
    assert_eq!(before.primary, None, "precondition: a new storage has no registered schema");

    let mut migrated = None;
    let mut during = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        migrated = Some(storage.migrate(&base_layout()));
        during = Some(declarations(&storage));
        Err(deliberate_rollback())
    });
    migrated
        .expect("the block ran")
        .expect("the migrate succeeds inside the level before the rollback");
    assert!(outcome.is_err(), "the block returned Err, so the level must roll back");

    let during = during.expect("the block ran");
    assert_eq!(
        during.primary,
        Some((KIT.to_string(), 1)),
        "the migrate registered Kit at version 1 before the rollback"
    );

    assert_restored(&before, &declarations(&storage));
}
