// codechi:test zit
use super::pg_layout_snapshot::pg_snapshot;
use super::storage_layout_ledger_support::{file_bytes, pg_at};
use crate::common::{sqlite_at::sqlite_at, ScratchDir, TestDatabase};
use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, Storage, StorageError, TableDeclaration};

type Run = fn(&dyn Storage, &SchemaDeclaration) -> Result<(), StorageError>;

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
    let rows: [(&str, Run); 2] = [("open", |s, d| s.open(d)), ("migrate", |s, d| s.migrate(d))];
    for (case, run) in rows {
        assert_eq!(run(storage, &declaration), Ok(()), "{case}");
        assert_eq!(storage.table_exists("added"), Ok(false), "{case}");
        assert_eq!(snapshot(), before, "{case}");
    }
}

#[test]
fn sqlite_open_and_migrate_at_the_declared_version_run_no_index_step() {
    let dir = ScratchDir::new("sqlite_declared_version_no_index_step");
    let path = dir.file("estate.sqlite");
    check_no_index_step(&sqlite_at(&path), || file_bytes(&path));
}

#[test]
fn pg_open_and_migrate_at_the_declared_version_run_no_index_step() {
    let Some(db) = TestDatabase::from_env("pg_declared_version_no_index_step") else { return };
    check_no_index_step(&pg_at(db.url()), || pg_snapshot(db.url()));
}
