// impl QueueCheckpointStore: kept whole, one inherent impl block (lease, construction, read, CAS, commit, prefix read, delete) over the store's private storage handle (S-535).

use crate::persistencekit::{PersistenceKitBackend, QUEUE_KIT_TABLE_NAME as TABLE};
use crate::{JobId, QueueBackend, QueueError, QueueKit, StreamId};
use persistence_kit::{IsolationLevel, StoragePredicate as P, TypedValue as V};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

use super::{
    checkpoint_key, col, error, is_checkpoint, new_row, predicate, prefix_range,
    CheckpointPrecondition, QueueCheckpointLease, QueueCheckpointStore, QueueCheckpointWrite,
};

impl QueueCheckpointStore {
    pub fn acquire_drain_lease(
        &self,
        stream: &StreamId,
    ) -> Result<Option<QueueCheckpointLease>, QueueError> {
        use persistence_kit::storage::BackendConfiguration;
        // A stream the lease could not name is an error, never `Ok(None)`:
        // callers read `None` as "another live drainer holds it" (SPEC § 6).
        crate::identifier::validate_stream_id(stream)?;
        match &self.storage.configuration().backend {
            BackendConfiguration::InMemory => Ok(Some(QueueCheckpointLease {
                stop: None,
                thread: None,
            })),
            BackendConfiguration::Sqlite { path, .. } => {
                let dir = std::path::Path::new(path).parent().ok_or_else(|| {
                    QueueError::BackendUnavailable("queue directory missing".into())
                })?;
                let lease = crate::DrainLease::new(
                    dir,
                    &stream.0,
                    format!("pid-{}-{}", std::process::id(), uuid::Uuid::new_v4()),
                );
                // SPEC I-8: sanctioned infrastructure clock read (lease liveness and heartbeat).
                if !lease.try_acquire(crate::wall_now_secs()) {
                    return Ok(None);
                }
                let (stop, receive_stop) = std::sync::mpsc::channel();
                let thread = std::thread::spawn(move || {
                    while matches!(
                        receive_stop.recv_timeout(std::time::Duration::from_secs(5)),
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    ) {
                        // SPEC I-8: sanctioned infrastructure clock read (lease liveness and heartbeat).
                        lease.heartbeat(crate::wall_now_secs());
                    }
                    lease.release();
                });
                Ok(Some(QueueCheckpointLease {
                    stop: Some(stop),
                    thread: Some(thread),
                }))
            }
            _ => Err(QueueError::BackendUnavailable(
                "checkpoint drain lease unavailable for this backend".into(),
            )),
        }
    }
    pub fn is_persistent(&self) -> bool {
        !matches!(
            self.storage.configuration().backend,
            persistence_kit::storage::BackendConfiguration::InMemory
        )
    }
    /// Build a store over the storage instance of `queue`'s
    /// `PersistenceKitBackend`; any other backend is
    /// `QueueError::BackendUnavailable`. Construction does no row operation, so
    /// it succeeds on an instance that lacks the QueueKit declaration; the
    /// store's first row operation on such an instance is refused as
    /// `QueueError::BackendUnavailable`.
    pub fn new<B: QueueBackend>(queue: &QueueKit<B>) -> Result<Self, QueueError> {
        let backend = queue
            .backend()
            .as_any()
            .downcast_ref::<PersistenceKitBackend>()
            .ok_or_else(|| {
                QueueError::BackendUnavailable("checkpoints require PersistenceKit".into())
            })?;
        Ok(Self {
            storage: backend.storage.clone(),
        })
    }

    pub fn read(&self, id: &JobId, stream: &StreamId) -> Result<Option<Vec<u8>>, QueueError> {
        let rows = self
            .storage
            .row_store()
            .query(TABLE, Some(&predicate(id, stream)), &[], Some(1), None)
            .map_err(error)?;
        rows.first()
            .map(|row| match row.get("payload") {
                Some(V::Blob(value)) => Ok(value.clone()),
                _ => Err(QueueError::BackendUnavailable(
                    "invalid checkpoint payload".into(),
                )),
            })
            .transpose()
    }

    pub fn compare_and_swap(
        &self,
        id: &JobId,
        stream: &StreamId,
        expected: Option<&[u8]>,
        payload: &[u8],
        stamp: HLC,
    ) -> Result<bool, QueueError> {
        let mut changed = false;
        self.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                let rows = txn.row_store().query(
                    TABLE,
                    Some(&predicate(id, stream)),
                    &[],
                    Some(1),
                    None,
                )?;
                if let Some(row) = rows.first() {
                    if let Some(V::Blob(previous)) = row.get("payload") {
                        if Some(previous.as_slice()) == expected {
                            changed = txn.row_store().update(
                                TABLE,
                                BTreeMap::from([("payload".into(), V::Blob(payload.to_vec()))]),
                                &predicate(id, stream),
                            )? == 1;
                        }
                    }
                } else if expected.is_none() {
                    // A duplicate key here means another writer won the race
                    // between this transaction's read and its insert: a lost
                    // swap the caller re-reads and retries, not a failure.
                    match txn.row_store().insert(TABLE, new_row(id, stream, payload, stamp)) {
                        Ok(_) => changed = true,
                        Err(persistence_kit::StorageError::DuplicateKey { .. }) => changed = false,
                        Err(e) => return Err(e),
                    }
                }
                Ok(())
            })
            .map_err(error)?;
        Ok(changed)
    }

    /// Apply every write in one serializable transaction, or none of them.
    /// Each write's precondition is checked first; any mismatch returns
    /// `false` before a row is touched. Then each write lands in order: a
    /// payload replaces or inserts the row, `None` deletes it. This is what
    /// lets a caller keep one logical record split across many keyed rows (a
    /// summary row fenced by its prior bytes plus unfenced detail rows)
    /// without a reader ever seeing half of a change.
    ///
    /// Returns `true` when every write applied; `false` when a precondition
    /// did not hold (nothing was written). A duplicate key on an insert is a
    /// lost race: the transaction rolls back and the call returns `false`.
    pub fn commit(&self, writes: &[QueueCheckpointWrite], stamp: HLC) -> Result<bool, QueueError> {
        if writes.is_empty() { return Ok(true); }
        let mut applied = false;
        let mut lost_race = false;
        let result = self.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            applied = false;
            for write in writes {
                let CheckpointPrecondition::Payload(expected) = &write.precondition else { continue };
                let rows = txn.row_store().query(TABLE, Some(&predicate(&write.id, &write.stream)), &[], Some(1), None)?;
                match rows.first() {
                    Some(row) => match row.get("payload") {
                        Some(V::Blob(previous)) if Some(previous) == expected.as_ref() => {}
                        _ => return Ok(()),
                    },
                    None if expected.is_some() => return Ok(()),
                    None => {}
                }
            }
            for write in writes {
                let Some(payload) = &write.payload else {
                    txn.row_store().delete(TABLE, &predicate(&write.id, &write.stream))?;
                    continue;
                };
                let updated = txn.row_store().update(
                    TABLE,
                    BTreeMap::from([("payload".into(), V::Blob(payload.clone()))]),
                    &predicate(&write.id, &write.stream),
                )?;
                if updated > 0 { continue; }
                match txn.row_store().insert(TABLE, new_row(&write.id, &write.stream, payload, stamp)) {
                    Ok(_) => {}
                    Err(persistence_kit::StorageError::DuplicateKey { table, key }) => {
                        // Returned as an error so the writes already made roll back.
                        lost_race = true;
                        return Err(persistence_kit::StorageError::DuplicateKey { table, key });
                    }
                    Err(e) => return Err(e),
                }
            }
            applied = true;
            Ok(())
        });
        match result {
            Ok(()) => Ok(applied),
            Err(_) if lost_race => Ok(false),
            Err(e) => Err(error(e)),
        }
    }

    /// Every retained checkpoint of `stream` whose logical id starts with
    /// `id_prefix`, with its id, read as one primary-key range per key form
    /// (stream-qualified, legacy bare). The cost is the number of matching
    /// rows, not the size of the stream. Sorted by id.
    pub fn payloads_with_prefix(&self, stream: &StreamId, id_prefix: &str) -> Result<Vec<(JobId, Vec<u8>)>, QueueError> {
        let qualified_prefix = checkpoint_key(&JobId(String::new()), stream);
        let rows = self
            .storage
            .row_store()
            .query(
                TABLE,
                // Ranges by id alone, fenced per row, for the reason `payloads_by_id` gives.
                Some(&P::Or(vec![prefix_range(&format!("{qualified_prefix}{id_prefix}")), prefix_range(id_prefix)])),
                &[],
                None,
                None,
            )
            .map_err(error)?;
        let mut found: BTreeMap<String, (bool, Vec<u8>)> = BTreeMap::new();
        for row in rows.into_iter().filter(|row| is_checkpoint(row, stream)) {
            let (Some(V::Text(row_id)), Some(V::Blob(payload))) = (row.get("id"), row.get("payload")) else {
                return Err(QueueError::BackendUnavailable("invalid checkpoint payload".into()));
            };
            let qualified = row_id.starts_with(&qualified_prefix);
            let id = if qualified { row_id[qualified_prefix.len()..].to_string() } else { row_id.clone() };
            if found.get(&id).is_some_and(|(q, _)| *q || !qualified) { continue; }
            found.insert(id, (qualified, payload.clone()));
        }
        Ok(found.into_iter().map(|(id, (_, payload))| (JobId(id), payload)).collect())
    }

    /// Run `block` with WAL checkpoints of this store's file deferred to `wal_pages` pages
    /// (`Storage::with_deferred_checkpoints`): a caller that commits checkpoints at a steady
    /// rate pays one checkpoint per bounded WAL, not one per commit.
    pub fn with_deferred_checkpoints<T>(&self, wal_pages: i64, block: impl FnOnce() -> T) -> Result<T, QueueError> {
        let mut block = Some(block);
        let mut output = None;
        self.storage
            .with_deferred_checkpoints(wal_pages, &mut || {
                if let Some(block) = block.take() { output = Some(block()); }
                Ok(())
            })
            .map_err(error)?;
        output.ok_or_else(|| QueueError::BackendUnavailable("deferred-checkpoint block did not run".into()))
    }

    /// Remove one retained checkpoint row, if present. A no-op (returns
    /// `false`) when no row matches `id`/`stream` — deleting an already-absent
    /// checkpoint is not an error.
    ///
    /// Callers use this when the checkpoint's subject is permanently retired
    /// (for example an expunged source), so the row is not retained
    /// indefinitely.
    pub fn delete(&self, id: &JobId, stream: &StreamId) -> Result<bool, QueueError> {
        let deleted = self
            .storage
            .row_store()
            .delete(TABLE, &predicate(id, stream))
            .map_err(error)?;
        Ok(deleted > 0)
    }

    pub fn payloads(&self, stream: &StreamId) -> Result<Vec<Vec<u8>>, QueueError> {
        self.storage
            .row_store()
            .query(
                TABLE,
                Some(&P::And(vec![
                    P::Eq(col("stream_id"), V::Text(stream.0.clone())),
                    P::Eq(col("status"), V::Text("checkpoint".into())),
                ])),
                &[],
                None,
                None,
            )
            .map_err(error)?
            .into_iter()
            .map(|row| match row.get("payload") {
                Some(V::Blob(value)) => Ok(value.clone()),
                _ => Err(QueueError::BackendUnavailable(
                    "invalid checkpoint payload".into(),
                )),
            })
            .collect()
    }
}
