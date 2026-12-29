// codechi:test rit
//! QUEUEKIT_SPEC "Retained operational checkpoints": `has_checkpoint` is one
//! limit-1 probe that reads no payload, for the stream-qualified key and the
//! legacy bare id alike. A recording row store sits between the checkpoint
//! store and InMemory storage and captures what each query asked for and what
//! it returned.
#![cfg(feature = "persistencekit")]
use persistence_kit::error::StorageResult;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageObserver, StoragePredicate,
    StorageRow, StorageTransaction, TypedValue,
};
use queuekit::{PersistenceKitBackend, QueueCheckpointStore, QueueKit, StreamId, QUEUE_KIT_TABLE_NAME};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// One recorded row-store query: what it asked for and what it returned.
#[derive(Debug, Clone)]
struct RecordedQuery {
    limit: Option<usize>,
    /// `None` for a plain `query`, the projection for `query_projected`.
    columns: Option<Vec<String>>,
    rows_returned: usize,
    payload_returned: bool,
}

#[derive(Default)]
struct QueryRecorder {
    queries: Mutex<Vec<RecordedQuery>>,
}
impl QueryRecorder {
    fn record(&self, limit: Option<usize>, columns: Option<&[&str]>, rows: &[StorageRow]) {
        self.queries.lock().unwrap().push(RecordedQuery {
            limit,
            columns: columns.map(|c| c.iter().map(|s| s.to_string()).collect()),
            rows_returned: rows.len(),
            payload_returned: rows.iter().any(|r| r.get("payload").is_some()),
        });
    }
    fn take(&self) -> Vec<RecordedQuery> {
        std::mem::take(&mut *self.queries.lock().unwrap())
    }
}

/// Forwarding storage whose row store records reads.
struct RecordingStorage {
    inner: Arc<dyn Storage>,
    recorder: Arc<QueryRecorder>,
}
impl Storage for RecordingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RecordingRowStore { base: self.inner.row_store(), recorder: self.recorder.clone() })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

/// Forwarding row store that records every read.
struct RecordingRowStore {
    base: Arc<dyn RowStore>,
    recorder: Arc<QueryRecorder>,
}
impl RowStore for RecordingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.base.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> {
        self.base.upsert(table, values, conflicts)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.base.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.base.delete(table, predicate)
    }
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query(table, predicate, order, limit, offset)?;
        self.recorder.record(limit, None, &rows);
        Ok(rows)
    }
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        let rows = self.base.query_projected(table, columns, predicate, order, limit, offset)?;
        self.recorder.record(limit, Some(columns), &rows);
        Ok(rows)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.base.count(table, predicate)
    }
}

/// Many bare-id checkpoint rows with large payloads under one prefix, and no
/// stream-qualified row: the call falls through to the bare-id probe. Every
/// query it issues asks for at most one row with a projection that leaves
/// `payload` out, and no payload comes back. The other-stream row and the
/// non-checkpoint row sort ahead of the real checkpoints, so a probe that
/// limited first and fenced afterwards would answer false.
#[test]
fn bare_id_fallback_is_one_row_without_payload() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let recorder = Arc::new(QueryRecorder::default());
    let storage = Arc::new(RecordingStorage { inner: inner.clone(), recorder: recorder.clone() });
    PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(storage));
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let stream = StreamId("probe".into());
    let insert_bare = |id: &str, stream: &str, status: &str| insert_row(&inner, id, stream, status);
    insert_bare("bar-a", "other", "checkpoint");
    insert_bare("bar-b", &stream.0, "new");
    for i in 0..64 {
        insert_bare(&format!("bar-c{i}"), &stream.0, "checkpoint");
    }

    recorder.take();
    assert!(store.has_checkpoint(&stream, "bar").unwrap());
    let probes = recorder.take();
    assert!(!probes.is_empty());
    for probe in &probes {
        assert_eq!(probe.limit, Some(1), "probe asked for {:?} rows", probe.limit);
        assert!(
            probe.columns.as_ref().is_some_and(|c| !c.is_empty() && !c.iter().any(|c| c == "payload")),
            "probe projection {:?} reads the payload",
            probe.columns
        );
        assert!(probe.rows_returned <= 1);
        assert!(!probe.payload_returned);
    }

    // The fence is part of the probe: another stream's bare row and a
    // non-checkpoint row of this stream are not checkpoints of `stream`.
    assert!(!store.has_checkpoint(&stream, "bar-a").unwrap());
    assert!(!store.has_checkpoint(&stream, "bar-b").unwrap());
    assert!(store.has_checkpoint(&StreamId("other".into()), "bar-a").unwrap());
}

/// Nothing reserves the `checkpoint:` id namespace on enqueue, so another
/// stream's row and an ordinary job of this stream can carry raw ids inside the
/// stream-qualified key range. Both sort ahead of the real qualified checkpoint,
/// so a qualified probe that limited first and fenced afterwards would get one
/// of them back and answer false.
#[test]
fn qualified_probe_fences_in_the_where() {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let recorder = Arc::new(QueryRecorder::default());
    let storage = Arc::new(RecordingStorage { inner: inner.clone(), recorder: recorder.clone() });
    PersistenceKitBackend::open_schema(storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(storage));
    let store = QueueCheckpointStore::new(&queue).unwrap();
    let stream = StreamId("probe".into());
    // The stream-qualified key of logical id `bar`: `checkpoint:<len>:<stream>:<id>`.
    let qualified = format!("checkpoint:{}:{}:bar", stream.0.len(), stream.0);

    insert_row(&inner, &format!("{qualified}-a"), "other", "checkpoint");
    insert_row(&inner, &format!("{qualified}-b"), &stream.0, "new");
    insert_row(&inner, &format!("{qualified}-c"), &stream.0, "checkpoint");

    recorder.take();
    assert!(store.has_checkpoint(&stream, "bar").unwrap());
    let probes = recorder.take();
    assert_eq!(probes.len(), 1, "the qualified probe alone should answer, got {probes:?}");
    for probe in &probes {
        assert_eq!(probe.limit, Some(1), "probe asked for {:?} rows", probe.limit);
        assert!(
            probe.columns.as_ref().is_some_and(|c| !c.is_empty() && !c.iter().any(|c| c == "payload")),
            "probe projection {:?} reads the payload",
            probe.columns
        );
        assert!(probe.rows_returned <= 1);
        assert!(!probe.payload_returned);
    }

    // The look-alike rows alone are not checkpoints of `stream`.
    assert!(!store.has_checkpoint(&stream, "bar-a").unwrap());
    assert!(!store.has_checkpoint(&stream, "bar-b").unwrap());
}

/// Inserts one queue row straight into the inner storage, bypassing enqueue,
/// with a large payload so a probe that read it would show.
fn insert_row(inner: &Arc<dyn Storage>, id: &str, stream: &str, status: &str) {
    let values: BTreeMap<String, TypedValue> = [
        ("id", TypedValue::Text(id.into())),
        ("stream_id", TypedValue::Text(stream.into())),
        ("physical_time", TypedValue::Int(1)),
        ("logical_count", TypedValue::Int(0)),
        ("node_id", TypedValue::Int(1)),
        ("priority", TypedValue::Int(50)),
        ("status", TypedValue::Text(status.into())),
        ("payload", TypedValue::Blob(vec![0xABu8; 16_384])),
        ("extensions", TypedValue::Text("{}".into())),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    inner.row_store().insert(QUEUE_KIT_TABLE_NAME, values).unwrap();
}
