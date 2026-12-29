// PersistenceKitBackend per QUEUEKIT_SPEC I-3 and B-1 to B-6.
// Kept over 150 lines only for its inline test modules, which reach the
// module's private items through `super::*`; its items are in `src/persistencekit/`.
//
// This module is gated on the "persistencekit" feature flag so the
// default (Filesystem-only) build carries no dependency on
// persistence-kit.
//
// Schema notes:
//   - Table: "queuekit_jobs"
//   - Columns: id (TEXT PK), stream_id, physical_time, logical_count,
//     node_id, priority (INT DEFAULT 50), status (TEXT), payload (BLOB),
//     extensions (TEXT JSON), signal_status (TEXT nullable),
//     artifacts (TEXT nullable), session_id (TEXT nullable).
//   - Indices: (status), (status, physical_time, logical_count, node_id),
//     (stream_id, status).
//   - append_only MUST be false: rows are updated in place.
//   - Dates stored as TEXT (ISO8601) where relevant; HLC stored as
//     three separate INT columns (physical_time, logical_count, node_id).
//
// Implementation notes:
//   - Storage traits are synchronous; every method returns its Result directly.
//   - `storage.transaction` takes a
//     `&mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>` because the
//     trait is object-safe; results are captured through the closure environment.
//   - watch() subscribes via `storage.observer().observe(table, events)`, which
//     returns a std::sync::mpsc::Receiver<TableChange>; blocking on the receiver
//     drives the watch loop.

#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::sync::Arc;

#[cfg(test)]
use persistence_kit::{StoragePredicate, TypedValue};
#[cfg(test)]
use persistence_kit::storage::{Storage, StorageTransaction};
#[cfg(test)]
use persistence_kit::predicate::OrderClause;
#[cfg(test)]
use persistence_kit::types::StorageRow;

#[cfg(test)]
use crate::backend::QueueBackend;
#[cfg(test)]
use crate::job::{Job, JobId, ObservationStatus, StreamId};

// ---------------------------------------------------------------------------
// Table name constant
// ---------------------------------------------------------------------------

mod queue_kit_table_name;

// ---------------------------------------------------------------------------
// Schema
// ---------------------------------------------------------------------------

mod queue_kit_schema;
mod queue_kit_schema_impl;

// ---------------------------------------------------------------------------
// Backend
// ---------------------------------------------------------------------------

mod persistence_kit_backend;
mod persistence_kit_backend_impl;

// ---------------------------------------------------------------------------
// QueueBackend impl
// ---------------------------------------------------------------------------

mod queue_backend_for_persistence_kit_backend;

mod storage_err;
mod newest_submitted_at;
mod with_claim_gate;
mod claim_if_open;
mod return_claimed_to_new;
mod release_claimed;
mod live_jobs;
mod list_jobs;
mod claim_key_order;

pub use persistence_kit_backend::PersistenceKitBackend;
pub use queue_kit_schema::QueueKitSchema;
pub use queue_kit_table_name::QUEUE_KIT_TABLE_NAME;
use storage_err::storage_err;
use newest_submitted_at::newest_submitted_at;

/// Every schema declaration this crate ships has a migration ladder that ends
/// exactly at its declared version (PERSISTENCEKIT_SPEC I-7,
/// `SchemaDeclaration::ladder_ends_at_declared_version`). A ladder that stopped
/// below would let the runner stamp the declared version past operations that
/// never ran. A new declaration joins this list.
#[cfg(test)]
mod ladder_end_tests {

    #[test]
    fn every_ladder_ends_at_its_declared_version() {
        let declarations: Vec<(&str, persistence_kit::SchemaDeclaration)> = vec![
            ("QueueKitSchema", super::QueueKitSchema::declaration()),
        ];
        for (name, declaration) in declarations {
            let end = declaration.migrations.iter().map(|m| m.to_version).max();
            assert!(
                declaration.ladder_ends_at_declared_version(),
                "{name}: declared {}, ladder ends at {end:?}",
                declaration.version
            );
        }
    }
}

/// QUEUEKIT_SPEC B-6 (R-68): a PersistenceKit drain writes one line naming
/// the job id of a claimed row it refused, never the stored text, and a report
/// when the guarded retire matched no row.
#[cfg(test)]
mod refused_log_tests {
    use super::*;
    use crate::job::HLC;
    use crate::refused_log::tap::capture;
    use persistence_kit::audit_log::AuditLog;
    use persistence_kit::blob_store::BlobStore;
    use persistence_kit::error::StorageResult;
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::observer::StorageObserver;
    use persistence_kit::row_store::RowStore;
    use persistence_kit::schema::SchemaDeclaration;
    use persistence_kit::storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome};
    use persistence_kit::types::RowHandle;
    use persistence_kit::BackendConfiguration;

    fn storage() -> Arc<InMemoryStorage> {
        let cfg = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
        let s = Arc::new(InMemoryStorage::new(cfg));
        PersistenceKitBackend::open_schema(s.as_ref()).unwrap();
        s
    }

    fn job(n: i64) -> Job {
        Job {
            id: JobId(format!("job-{n}")),
            stream_id: StreamId("unreadable-ext".to_string()),
            submitted_at: HLC { physical_time: 1_780_000_000_000 + n, logical_count: 0, node_id: 1 },
            priority: 50,
            payload: format!("p{n}").into_bytes(),
            extensions: serde_json::Map::new(),
        }
    }

    fn id_pred(id: &str) -> StoragePredicate {
        StoragePredicate::Eq(PersistenceKitBackend::col("id"), TypedValue::Text(id.to_string()))
    }

    /// Writes a readable job and one whose stored extensions do not parse;
    /// when `stored_id` is given the unreadable row's id is rewritten to it,
    /// around the backend. Returns the id the unreadable row holds.
    fn seed(storage: &Arc<InMemoryStorage>, stored_id: Option<&str>) -> String {
        let backend = PersistenceKitBackend::new(storage.clone());
        backend.write(&job(1)).unwrap();
        backend.write(&job(2)).unwrap();
        let mut values = BTreeMap::new();
        values.insert("extensions".to_string(), TypedValue::Text("{not json".to_string()));
        assert_eq!(Storage::row_store(storage.as_ref()).update(QUEUE_KIT_TABLE_NAME, values, &id_pred("job-2")).unwrap(), 1);
        let Some(stored) = stored_id else { return "job-2".to_string() };
        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Text(stored.to_string()));
        assert_eq!(Storage::row_store(storage.as_ref()).update(QUEUE_KIT_TABLE_NAME, values, &id_pred("job-2")).unwrap(), 1);
        stored.to_string()
    }

    fn drain(backend: &PersistenceKitBackend) -> (Vec<String>, Vec<String>) {
        let (drained, lines) = capture(|| backend.drain_available(100_000).unwrap());
        (drained.into_iter().map(|(j, _)| j.id.0).collect(), lines)
    }

    #[test]
    fn a_retired_refused_row_logs_one_line_naming_the_job() {
        let s = storage();
        let id = seed(&s, None);
        let backend = PersistenceKitBackend::new(s);
        let (ids, lines) = drain(&backend);
        assert_eq!(ids, ["job-1"]);
        assert_eq!(lines, [format!(
            "[QueueKit] drain refused job {id}: stored row does not decode (decodingFailed); retired as done/blocked")]);
        assert!(!lines.concat().contains("not json"));
        let (ids, lines) = drain(&backend);
        assert!(ids.is_empty());
        assert!(lines.is_empty(), "a retired row is not refused again");
    }

    #[test]
    fn a_retire_that_matches_no_row_logs_a_report() {
        let s = storage();
        let id = seed(&s, None);
        let backend = PersistenceKitBackend::new(Arc::new(RetireMissStorage { inner: s }));
        let (ids, lines) = drain(&backend);
        assert_eq!(ids, ["job-1"]);
        assert_eq!(lines, [format!(
            "[QueueKit] drain refused job {id}: stored row does not decode (decodingFailed); the retire matched no row, so it stays in cur")]);
    }

    #[test]
    fn a_crafted_stored_id_is_escaped() {
        let s = storage();
        seed(&s, Some("job-2\ndrain refused job x"));
        let backend = PersistenceKitBackend::new(s);
        let (ids, lines) = drain(&backend);
        assert_eq!(ids, ["job-1"]);
        assert_eq!(lines, ["[QueueKit] drain refused job job-2\\u{a}drain\\u{20}refused\\u{20}job\\u{20}x: stored row does not decode (decodingFailed); retired as done/blocked"]);
    }

    /// Forwarding row store whose retire update (the one that sets
    /// `signal_status = "blocked"`) matches no row: it writes nothing and
    /// returns 0. Every other call goes to the inner store.
    struct RetireMissRowStore {
        inner: Arc<dyn RowStore>,
    }

    impl RowStore for RetireMissRowStore {
        fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
            self.inner.insert(table, values)
        }
        fn upsert(
            &self,
            table: &str,
            values: BTreeMap<String, TypedValue>,
            conflict_columns: &[String],
        ) -> StorageResult<RowHandle> {
            self.inner.upsert(table, values, conflict_columns)
        }
        fn update(
            &self,
            table: &str,
            values: BTreeMap<String, TypedValue>,
            predicate: &StoragePredicate,
        ) -> StorageResult<usize> {
            let blocked = TypedValue::Text(ObservationStatus::Blocked.raw().to_string());
            if values.get("signal_status") == Some(&blocked) {
                return Ok(0);
            }
            self.inner.update(table, values, predicate)
        }
        fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
            self.inner.delete(table, predicate)
        }
        fn query(
            &self,
            table: &str,
            predicate: Option<&StoragePredicate>,
            order_by: &[OrderClause],
            limit: Option<usize>,
            offset: Option<usize>,
        ) -> StorageResult<Vec<StorageRow>> {
            self.inner.query(table, predicate, order_by, limit, offset)
        }
        fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
            self.inner.count(table, predicate)
        }
    }

    /// A real transaction of the inner storage, seen through `RetireMissRowStore`.
    struct RetireMissTxn<'a> {
        inner: &'a dyn StorageTransaction,
    }

    impl StorageTransaction for RetireMissTxn<'_> {
        fn row_store(&self) -> Arc<dyn RowStore> {
            Arc::new(RetireMissRowStore { inner: self.inner.row_store() })
        }
        fn blob_store(&self) -> Arc<dyn BlobStore> {
            self.inner.blob_store()
        }
        fn audit_log(&self) -> Arc<dyn AuditLog> {
            self.inner.audit_log()
        }
    }

    /// Forwarding storage whose transactions miss the drain's retire update.
    struct RetireMissStorage {
        inner: Arc<dyn Storage>,
    }

    impl Storage for RetireMissStorage {
        fn configuration(&self) -> &EstateConfiguration {
            self.inner.configuration()
        }
        fn row_store(&self) -> Arc<dyn RowStore> {
            self.inner.row_store()
        }
        fn blob_store(&self) -> Arc<dyn BlobStore> {
            self.inner.blob_store()
        }
        fn audit_log(&self) -> Arc<dyn AuditLog> {
            self.inner.audit_log()
        }
        fn observer(&self) -> Arc<dyn StorageObserver> {
            self.inner.observer()
        }
        fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
            self.inner.open(schema)
        }
        fn close(&self) -> StorageResult<()> {
            self.inner.close()
        }
        fn current_schema_version(&self) -> StorageResult<i32> {
            self.inner.current_schema_version()
        }
        fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
            self.inner.current_schema_version_for(kit_id)
        }
        fn rename_schema_kit(
            &self,
            old_kit_id: &str,
            new_kit_id: &str,
        ) -> StorageResult<SchemaKitRenameOutcome> {
            self.inner.rename_schema_kit(old_kit_id, new_kit_id)
        }
        fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
            self.inner.migrate(schema)
        }
        fn transaction(
            &self,
            isolation: IsolationLevel,
            block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
        ) -> StorageResult<()> {
            self.inner.transaction(isolation, &mut |txn| block(&RetireMissTxn { inner: txn }))
        }
    }
}
