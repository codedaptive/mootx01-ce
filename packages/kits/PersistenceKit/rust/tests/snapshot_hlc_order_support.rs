// Setup for snapshot_hlc_order_tests: the registry store, corrupt-row fixtures and the row-per-test harness.
use persistence_kit::{
    inmemory::InMemoryStorage,
    snapshot_registry::{attestations_table_declaration, registry_table_declaration},
    error::StorageError, SchemaDeclaration, Storage, TypedValue,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub(crate) fn storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&SchemaDeclaration::new("SnapshotOrderKit", 1, vec![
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

/// Inserts one registry row whose `column` holds `value`; the other HLC columns hold 0.
pub(crate) fn insert_corrupt_row(storage: &InMemoryStorage, column: &str, value: TypedValue) {
    let mut row: std::collections::BTreeMap<String, TypedValue> = [
        ("snapshot_id".into(), TypedValue::Text("corrupt".into())),
        ("hlc".into(), TypedValue::Hlc(HLC::new(0, 0, 0))),
        ("label".into(), TypedValue::Null),
        ("created_at".into(), TypedValue::Timestamp(1_700_000_000)),
        ("physical_time".into(), TypedValue::Int(0)),
        ("logical_count".into(), TypedValue::Int(0)),
        ("node_id".into(), TypedValue::Int(0)),
    ].into_iter().collect();
    row.insert(column.into(), value);
    storage.row_store().insert("snapshot_registry", row).expect("insert corrupt registry row");
}

pub(crate) fn assert_corrupt(name: &str, result: Result<impl std::fmt::Debug, StorageError>, column: &str, stored_text: &str) {
    match result {
        Err(StorageError::CorruptStoredValue { table, column: c, stored_text: t }) => {
            assert_eq!((table.as_str(), c.as_str(), t.as_str()), ("snapshot_registry", column, stored_text), "{name}");
        }
        other => panic!("{name}: expected CorruptStoredValue, got {other:?}"),
    }
}
