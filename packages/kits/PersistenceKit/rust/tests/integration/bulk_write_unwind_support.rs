//! Scratch SQLite storage and row reporting for unwind integration tests.
#![cfg(feature = "test-support")]

use crate::common::{ScratchDir, Scratched};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel,
    SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use uuid::Uuid;

pub(crate) fn scratch_path() -> Scratched<String> {
    let dir = ScratchDir::new("pk-bulk-unwind");
    Scratched::new(dir.file("estate.sqlite"), dir)
}

pub(crate) fn open_storage(path: &str) -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.into(), busy_timeout_secs: 5.0 },
    )).expect("construct storage");
    storage.open(&SchemaDeclaration::new(
        "BulkUnwindTestKit", 1,
        vec![TableDeclaration::new(
            "bulk",
            vec![ColumnDeclaration::text("row_id"), ColumnDeclaration::text("payload")],
            vec!["row_id".into()],
        )],
    )).expect("open schema");
    storage
}

pub(crate) fn row(id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("row_id".into(), TypedValue::Text(id.into())),
        ("payload".into(), TypedValue::Text("value".into())),
    ])
}

pub(crate) fn write_and_count(storage: &SqliteStorage, name: &str) {
    storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        tx.row_store().insert("bulk", row("after"))?;
        Ok(())
    }).unwrap_or_else(|error| panic!("{name}: write failed: {error:?}"));
    assert_eq!(storage.row_store().count("bulk", None)
        .unwrap_or_else(|error| panic!("{name}: count failed: {error:?}")), 1, "{name}: committed row count");
}

pub(crate) fn report_rows<T: Copy>(rows: &[(&str, T)], run: impl Fn(&str, T)) {
    let mut failed = Vec::new();
    for &(name, case) in rows {
        if catch_unwind(AssertUnwindSafe(|| run(name, case))).is_err() {
            eprintln!("row {name}: FAILED");
            failed.push(name);
        } else {
            eprintln!("row {name}: ok");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
