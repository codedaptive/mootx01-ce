//! Transaction fixtures: a committed block persists, an `Err` block rolls back.

use persistence_kit::{IsolationLevel, StorageError, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{Factory, test_schema};

/// Transaction fixtures — a committed block persists its writes; a block that
/// returns `Err` rolls back, leaving the store untouched. The block drives its
/// mutations through the `StorageTransaction` sub-stores (same session as the
/// open BEGIN…COMMIT bracket).
pub(super) fn transaction_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&test_schema()).expect("open");

    fn make_row(name: &str) -> BTreeMap<String, TypedValue> {
        let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
        row.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
        row.insert("flags".into(), TypedValue::Bitmap(0));
        row.insert("name".into(), TypedValue::Text(name.into()));
        row.insert("count".into(), TypedValue::Int(1));
        row.insert("created".into(), TypedValue::Timestamp(1_700_000_000));
        row
    }

    // A committed transaction persists every write in the block.
    storage
        .transaction(IsolationLevel::Serializable, &mut |tx| {
            let rows = tx.row_store();
            rows.insert("items", make_row("committed-a"))?;
            rows.insert("items", make_row("committed-b"))?;
            Ok(())
        })
        .expect("commit");
    assert_eq!(
        storage.row_store().count("items", None).unwrap(),
        2,
        "{backend}: committed writes persist"
    );

    // A transaction whose block returns Err rolls back: its writes vanish and
    // the error propagates to the caller.
    let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        let rows = tx.row_store();
        rows.insert("items", make_row("rolled-back"))?;
        Err(StorageError::BackendError {
            underlying: "intentional rollback".into(),
        })
    });
    assert!(
        result.is_err(),
        "{backend}: rollback propagates the block error"
    );
    assert_eq!(
        storage.row_store().count("items", None).unwrap(),
        2,
        "{backend}: rolled-back writes are discarded"
    );

    storage.close().unwrap();
}
