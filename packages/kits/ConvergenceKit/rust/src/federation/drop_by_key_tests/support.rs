//! Setup for `drop_by_key_tests`. Past 150 lines: one set of helpers serves
//! drop-by-key on both side tables (_fed_outbox and _fed_pending_skew), with
//! the refusing-transaction double; under the 300-line limit for test files.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{IsolationLevel, OrderClause, RowHandle, RowStore, Storage, StorageError,
    StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue};
use std::collections::BTreeMap;

/// An in-memory storage with the Federation side tables declared.
pub(super) fn make_storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table");
    s
}

/// The deterministic key `n` (UUIDs with hex letters, so the two spellings differ).
pub(super) fn key(n: u128) -> Uuid {
    Uuid::from_u128(0xabcd_ef00_0000_0000_0000_0000_0000_0000 | n)
}

/// Plant one `_fed_outbox` entry for (`table`, `row_key` as written).
pub(super) fn plant_outbox(storage: &dyn Storage, table: &str, row_key: &str) {
    let entry = FedOutboxEntry {
        id: Uuid::new_v4(),
        table_name: table.to_string(),
        row_key: row_key.to_string(),
        hlc_wire: HLC { physical_time: 1000, logical_count: 0, node_id: 1 }.wire_bytes().to_vec(),
        payload: b"{}".to_vec(),
        enqueued_at: "2026-10-29T00:00:00Z".to_string(),
    };
    fed_outbox_append(&*storage.row_store(), &entry, FED_OUTBOX_TABLE).expect("plant _fed_outbox");
}

/// Hold one skew record for (`table`, `row_key`) at physical time `at`.
pub(super) fn plant_skew(storage: &dyn Storage, table: &str, row_key: Uuid, at: i64) {
    let record = SyncRecord::new_tombstone(table, row_key,
        HLC { physical_time: at, logical_count: 0, node_id: 1 }, 2, "drop-by-key-kit");
    fed_skew_enqueue(&storage.row_store(), &record, 1_000).expect("plant _fed_pending_skew");
}

/// Hold one skew row whose row_key is written exactly as `row_key`.
pub(super) fn plant_skew_raw(storage: &dyn Storage, table: &str, row_key: &str) {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    values.insert("table_name".to_string(), TypedValue::Text(table.to_string()));
    values.insert("row_key".to_string(), TypedValue::Text(row_key.to_string()));
    values.insert("schema_version".to_string(), TypedValue::Int(2));
    values.insert("received_at".to_string(), TypedValue::Text("2026-10-29T00:00:00Z".to_string()));
    values.insert("payload".to_string(), TypedValue::Blob(b"{}".to_vec()));
    storage.row_store().upsert(FED_PENDING_SKEW_TABLE, values, &["id".to_string()])
        .expect("plant raw _fed_pending_skew");
}

/// Every (table_name, row_key) in `side_table`, sorted.
pub(super) fn keys_in(storage: &dyn Storage, side_table: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = storage.row_store()
        .query(side_table, None, &[], None, None).expect("query side table")
        .iter()
        .map(|row| match (row.get("table_name"), row.get("row_key")) {
            (Some(TypedValue::Text(t)), Some(TypedValue::Text(k))) => (t.clone(), k.clone()),
            _ => panic!("side-table row without text table_name/row_key"),
        })
        .collect();
    out.sort();
    out
}

/// The drop function under test, chosen by side table.
pub(super) type DropFn = fn(&dyn StorageTransaction, &str, &[Uuid]) -> StorageResult<usize>;

/// Run `drop` inside one committed transaction and return its count.
pub(super) fn drop_committed(storage: &dyn Storage, drop: DropFn, table: &str, keys: &[Uuid]) -> usize {
    let mut dropped = None;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        dropped = Some(drop(txn, table, keys)?);
        Ok(())
    }).expect("transaction commits");
    dropped.expect("the block ran")
}

/// Run `drop` inside a block that then fails; the transaction rolls back.
/// Before the abort, the drop must have reported `expected` and left
/// `side_table` empty inside the transaction, so the rollback test proves a
/// real delete was undone rather than a delete that never happened.
pub(super) fn drop_then_fail(storage: &dyn Storage, drop: DropFn, side_table: &str, table: &str, keys: &[Uuid],
    expected: usize) {
    let mut seen = None;
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let n = drop(txn, table, keys)?;
        let left = txn.row_store().count(side_table, None)?;
        seen = Some((n, left));
        Err(StorageError::BackendError { underlying: "caller aborts after the drop".into() })
    });
    assert!(result.is_err(), "the block's error is returned");
    assert_eq!(seen, Some((expected, 0)), "inside the transaction the drop deleted every planted row");
}

// ---- the failing transaction double ----

/// The error the double answers with.
fn refusal() -> StorageError {
    StorageError::ConstraintViolation { detail: "drop-by-key refused".into() }
}

/// Row store whose deletes on `refused` fail with `refusal()`; all else forwards.
struct RefusingDeletes { inner: Arc<dyn RowStore>, refused: &'static str }
/// Transaction whose row store is `RefusingDeletes` over the real transaction's.
struct RefusingTxn<'a> { inner: &'a dyn StorageTransaction, refused: &'static str }

impl RefusingDeletes {
    /// `refusal()` when `t` is the refused side table.
    fn check(&self, t: &str) -> StorageResult<()> {
        if t == self.refused { Err(refusal()) } else { Ok(()) }
    }
}

impl RowStore for RefusingDeletes {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.check(t)?;
        self.inner.delete(t, p)
    }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert_sync(t, v)
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert_sync(t, v, c)
    }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.check(t)?;
        self.inner.delete_sync(t, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>)
        -> StorageResult<Vec<StorageRow>> { self.inner.query(t, p, o, l, f) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
}

impl StorageTransaction for RefusingTxn<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingDeletes { inner: self.inner.row_store(), refused: self.refused })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

/// Run `drop` through a transaction whose deletes on `side_table` fail, and
/// return what `drop` returned.
pub(super) fn drop_through_refusal(storage: &dyn Storage, drop: DropFn, side_table: &'static str, keys: &[Uuid])
    -> StorageResult<usize> {
    let mut got = None;
    let _ = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let refusing = RefusingTxn { inner: txn, refused: side_table };
        let r = drop(&refusing, "items", keys);
        let failed = r.is_err();
        got = Some(r);
        if failed { Err(refusal()) } else { Ok(()) }
    });
    got.expect("the block ran")
}
