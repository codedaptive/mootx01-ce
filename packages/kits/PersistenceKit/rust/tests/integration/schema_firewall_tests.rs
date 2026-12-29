use super::storage_layout_ledger_support::*;
use crate::common::{sqlite_at::sqlite_at, ScratchDir, TestDatabase};
use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, Storage, StorageError,
    TableDeclaration,
};

fn declaration(kit: &str, version: i32) -> SchemaDeclaration {
    let table = TableDeclaration::new("extra", vec![ColumnDeclaration::text("id")], vec!["id".into()]);
    SchemaDeclaration::new(kit, version, vec![table]).with_migrations(vec![Migration {
        from_version: 0,
        to_version: version,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some("DROP TABLE extra".into()),
            postgresql: Some("DROP TABLE extra".into()),
        }],
    }])
}

fn check_firewall<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&kit()).unwrap();
    let before = snapshot();
    for result in [storage.open(&declaration("k", 2)), storage.migrate(&declaration("k", 2))] {
        assert_eq!(result, Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "k".into(),
            stored_version: 1,
            declared_version: 2,
        }));
        assert_eq!(snapshot(), before);
    }
    storage.open(&declaration("k", 1)).unwrap();
    storage.migrate(&declaration("k", 1)).unwrap();
    assert_eq!(storage.table_exists("extra"), Ok(false));
    assert_eq!(snapshot(), before);
    storage.open(&declaration("second", 2)).unwrap();
    assert_eq!(storage.table_exists("extra"), Ok(true));
    assert_eq!(storage.current_schema_version_for("second"), Ok(2));
    assert_eq!(storage.current_schema_version_for("k"), Ok(1));
}

#[test]
fn sqlite_frozen_kit_current_reopen_and_second_kit() {
    let dir = ScratchDir::new("sqlite_schema_firewall");
    let path = dir.file("estate.sqlite");
    check_firewall(&sqlite_at(&path), || file_bytes(&path));
}

#[test]
fn postgres_frozen_kit_current_reopen_and_second_kit() {
    let Some(db) = TestDatabase::from_env("postgres_schema_firewall") else { return };
    check_firewall(&pg_at(db.url()), || pg_state(db.url()));
}
