// Setup for sqlite_snapshot_hlc_order_tests: a scratch SQLite registry store and the row-per-test harness.
use persistence_kit::{
    snapshot_registry::{attestations_table_declaration, registry_table_declaration},
    error::StorageError, SchemaDeclaration, SqliteStorage, Storage,
};
use crate::common::{uncached_sqlite_storage, Scratched};

pub(crate) fn storage() -> Scratched<SqliteStorage> {
    let storage = uncached_sqlite_storage!();
    storage.open(&SchemaDeclaration::new("SQLiteSnapshotOrderKit", 1, vec![
        registry_table_declaration(), attestations_table_declaration(),
    ])).expect("open");
    storage
}

// Rust's built-in test harness has no parameterized tests; this gives each row its own result.
macro_rules! cases {
    ($runner:ident; $($name:ident: $($arg:expr),+;)+) => {
        $(#[test] fn $name() { $runner(stringify!($name), $($arg),+); })+
    };
}
pub(crate) use cases;

pub(crate) fn assert_corrupt(result: Result<impl std::fmt::Debug, StorageError>) {
    match result {
        Err(StorageError::CorruptStoredValue { table, column, stored_text }) => {
            assert_eq!((table.as_str(), column.as_str(), stored_text.as_str()),
                ("snapshot_registry", "physical_time", "x"));
        }
        other => panic!("expected CorruptStoredValue, got {other:?}"),
    }
}
