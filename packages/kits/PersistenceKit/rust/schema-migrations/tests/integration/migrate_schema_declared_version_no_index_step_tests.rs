// codechi:test zit
use super::pg_layout_snapshot::pg_snapshot;
use crate::common::TestDatabase;
use crate::support::{pg_at, sqlite_at, ScratchDir};
use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, Storage, TableDeclaration};
use persistence_kit_schema_migrations::{migrate_schema, mint_schema_upgrade_admission};

fn tagged(name: &str) -> TableDeclaration {
    TableDeclaration::new(name, vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("tag")], vec!["id".into()])
}

fn check_no_index_step<T: Eq + std::fmt::Debug>(storage: &dyn Storage, snapshot: impl Fn() -> T) {
    storage.open(&SchemaDeclaration::new("k", 1, vec![tagged("base")])).expect("kit k at 1");
    let before = snapshot();
    let declaration = SchemaDeclaration::new("k", 1, vec![tagged("base"), tagged("added")]).with_indices(vec![
        IndexDeclaration::new("idx_base_tag", "base", vec!["tag".into()]),
        IndexDeclaration::new("idx_added_tag", "added", vec!["tag".into()]),
    ]);
    assert_eq!(migrate_schema(storage, &declaration, Some(&mint_schema_upgrade_admission())), Ok(()));
    assert_eq!(storage.table_exists("added"), Ok(false));
    assert_eq!(snapshot(), before);
}

#[test]
fn sqlite_migrate_schema_at_the_declared_version_runs_no_index_step() {
    let dir = ScratchDir::new("migrate_schema_no_index_step");
    let path = dir.file();
    let bytes = || (std::fs::read(&path).ok(), std::fs::read(format!("{path}-wal")).ok());
    check_no_index_step(&sqlite_at(&path), bytes);
}

#[test]
fn pg_migrate_schema_at_the_declared_version_runs_no_index_step() {
    let Some(db) = TestDatabase::from_env("migrate_schema_no_index_step_pg") else { return };
    check_no_index_step(&pg_at(db.url()), || pg_snapshot(db.url()));
}
