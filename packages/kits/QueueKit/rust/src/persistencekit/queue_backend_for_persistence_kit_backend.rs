// impl QueueBackend for PersistenceKitBackend: kept whole, one trait impl block, which Rust cannot split across files (S-535).

use std::collections::{BTreeMap, BTreeSet};

use persistence_kit::{IsolationLevel, StorageEvent, StoragePredicate, TypedValue};
use persistence_kit::storage::StorageTransaction;
use persistence_kit::types::Column;

use crate::backend::{QueueBackend, WatchHandler};
use crate::error::QueueError;
use crate::identifier::validate_job_identifiers;
use crate::job::{ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId, HLC};

use super::{newest_submitted_at, storage_err, PersistenceKitBackend, QUEUE_KIT_TABLE_NAME};

impl QueueBackend for PersistenceKitBackend {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn claim_pass(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Option<Vec<(Job, SessionId)>>, QueueError> {
        self.claim_if_open(stream, limit)
    }

    // Bare insert per SPEC B-1 — DO NOT wrap in transaction. The identifiers
    // are validated first (SPEC § 6), so a job the Filesystem backend or the
    // drain lease would refuse is refused here too.
    fn write(&self, job: &Job) -> Result<(), QueueError> {
        validate_job_identifiers(job)?;
        let ext_json = serde_json::to_string(
            &serde_json::Value::Object(job.extensions.clone())
        ).map_err(|e| QueueError::WriteFailed(e.to_string()))?;

        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Text(job.id.0.clone()));
        values.insert("stream_id".to_string(), TypedValue::Text(job.stream_id.0.clone()));
        values.insert("physical_time".to_string(), TypedValue::Int(job.submitted_at.physical_time));
        values.insert("logical_count".to_string(), TypedValue::Int(job.submitted_at.logical_count as i64));
        values.insert("node_id".to_string(), TypedValue::Int(job.submitted_at.node_id as i64));
        values.insert("priority".to_string(), TypedValue::Int(job.priority));
        values.insert("status".to_string(), TypedValue::Text("new".to_string()));
        values.insert("payload".to_string(), TypedValue::Blob(job.payload.clone()));
        values.insert("extensions".to_string(), TypedValue::Text(ext_json));

        self.storage.row_store()
            .insert(QUEUE_KIT_TABLE_NAME, values)
            .map(|_| ())
            .map_err(|e| QueueError::WriteFailed(e.to_string()))
    }

    // Enqueue all jobs in ONE transaction instead of N autocommits. On the SQLite
    // queue.sqlite a per-job autocommit is a full commit each; wrapping the inserts
    // in a single transaction keeps the bulk-reindex enqueue cheap. Row value-maps
    // are built up front so serialization can surface a QueueError before the
    // transaction; `.read_committed` matches the per-job `write()` isolation — bare
    // inserts (status="new"), just batched.
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> {
        if jobs.is_empty() {
            return Ok(0);
        }
        let mut rows: Vec<BTreeMap<String, TypedValue>> = Vec::with_capacity(jobs.len());
        for job in jobs {
            // SPEC § 6, before the transaction opens.
            validate_job_identifiers(job)?;
            let ext_json = serde_json::to_string(&serde_json::Value::Object(job.extensions.clone()))
                .map_err(|e| QueueError::WriteFailed(e.to_string()))?;
            let mut values = BTreeMap::new();
            values.insert("id".to_string(), TypedValue::Text(job.id.0.clone()));
            values.insert("stream_id".to_string(), TypedValue::Text(job.stream_id.0.clone()));
            values.insert("physical_time".to_string(), TypedValue::Int(job.submitted_at.physical_time));
            values.insert("logical_count".to_string(), TypedValue::Int(job.submitted_at.logical_count as i64));
            values.insert("node_id".to_string(), TypedValue::Int(job.submitted_at.node_id as i64));
            values.insert("priority".to_string(), TypedValue::Int(job.priority));
            values.insert("status".to_string(), TypedValue::Text("new".to_string()));
            values.insert("payload".to_string(), TypedValue::Blob(job.payload.clone()));
            values.insert("extensions".to_string(), TypedValue::Text(ext_json));
            rows.push(values);
        }
        self.storage
            .transaction(
                IsolationLevel::ReadCommitted,
                &mut |txn: &dyn StorageTransaction| {
                    let rs = txn.row_store();
                    for values in &rows {
                        rs.insert(QUEUE_KIT_TABLE_NAME, values.clone())?;
                    }
                    Ok(())
                },
            )
            .map_err(|e| QueueError::WriteFailed(e.to_string()))?;
        Ok(jobs.len())
    }

    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(self.claim_if_open(None, limit)?.unwrap_or_default())
    }

    // Serializable update guarded by status="cur" per SPEC B-4.
    fn complete(
        &self,
        job_id: &JobId,
        status: ObservationStatus,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<(), QueueError> {
        if !status.is_terminal() {
            return Err(QueueError::InvalidTerminalStatus(status.raw().to_string()));
        }

        let artifacts_text = Self::encode_artifacts(&artifacts)?;
        let mut affected: usize = 0;

        self.storage.transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
            let mut update_vals = BTreeMap::new();
            update_vals.insert("status".to_string(), TypedValue::Text("done".to_string()));
            update_vals.insert("signal_status".to_string(), TypedValue::Text(status.raw().to_string()));
            update_vals.insert("artifacts".to_string(), TypedValue::Text(artifacts_text.clone()));

            let guard = StoragePredicate::And(vec![
                StoragePredicate::Eq(
                    Column::new(QUEUE_KIT_TABLE_NAME, "id"),
                    TypedValue::Text(job_id.0.clone()),
                ),
                StoragePredicate::Eq(
                    Column::new(QUEUE_KIT_TABLE_NAME, "status"),
                    TypedValue::Text("cur".to_string()),
                ),
            ]);

            affected = txn.row_store()
                .update(QUEUE_KIT_TABLE_NAME, update_vals, &guard)?;
            Ok(())
        }).map_err(storage_err)?;

        if affected == 0 {
            return Err(QueueError::JobNotFound(job_id.0.clone()));
        }
        Ok(())
    }

    fn release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError> {
        self.release_claimed(job_id, session)
    }

    fn in_flight(&self) -> Result<Vec<Job>, QueueError> {
        self.list_jobs(&["cur"], None)
    }

    /// Count in-flight jobs (status = "cur") across every stream: one SQL
    /// aggregate, no row is read or decoded.
    fn in_flight_count(&self) -> Result<usize, QueueError> {
        let pred = StoragePredicate::Eq(
            Self::col("status"),
            TypedValue::Text("cur".to_string()),
        );
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    /// Count in-flight jobs (status = "cur") belonging to `stream`: one SQL
    /// aggregate over `idx_queuekit_stream (stream_id, status)`, no row is read
    /// or decoded.
    fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let pred = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Self::col("status"),
                TypedValue::Text("cur".to_string()),
            ),
            StoragePredicate::Eq(
                Self::col("stream_id"),
                TypedValue::Text(stream.0.clone()),
            ),
        ]);
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    /// Count outstanding jobs (status "new" or "cur") across every stream in
    /// ONE SQL aggregate, so the count is a single snapshot: a concurrent
    /// `reclaim_in_flight_for_stream` (one UPDATE) or one `release_jobs` chunk
    /// (one UPDATE per `RELEASE_CHUNK` ids) is seen either wholly before or
    /// wholly after, never half.
    fn outstanding_count(&self) -> Result<usize, QueueError> {
        let pred = StoragePredicate::In(
            Self::col("status"),
            vec![TypedValue::Text("new".to_string()), TypedValue::Text("cur".to_string())],
        );
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    fn newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError> {
        newest_submitted_at(self, stream)
    }

    /// Stream-scoped single-snapshot outstanding count (see
    /// `outstanding_count`).
    fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let pred = StoragePredicate::And(vec![
            StoragePredicate::In(
                Self::col("status"),
                vec![TypedValue::Text("new".to_string()), TypedValue::Text("cur".to_string())],
            ),
            StoragePredicate::Eq(
                Self::col("stream_id"),
                TypedValue::Text(stream.0.clone()),
            ),
        ]);
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError> {
        self.list_jobs(&["done"], stream_id)
    }

    fn purge_completed(
        &self,
        stream: &StreamId,
        submitted_before_ms: i64,
        limit: usize,
    ) -> Result<usize, QueueError> {
        if limit == 0 {
            return Ok(0);
        }
        let guard = StoragePredicate::And(vec![
            StoragePredicate::Eq(Self::col("status"), TypedValue::Text("done".to_string())),
            StoragePredicate::Eq(Self::col("stream_id"), TypedValue::Text(stream.0.clone())),
        ]);
        let selection = StoragePredicate::And(vec![
            guard.clone(),
            StoragePredicate::Lt(Self::col("physical_time"), TypedValue::Int(submitted_before_ms)),
        ]);
        let mut removed: usize = 0;
        self.storage.transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
            removed = 0;
            let rows = txn
                .row_store()
                .query_projected(QUEUE_KIT_TABLE_NAME, &["id"], Some(&selection), &Self::claim_key_order(), Some(limit), None)?;
            if rows.is_empty() {
                return Ok(());
            }
            let ids: Vec<TypedValue> = rows.iter().filter_map(|row| row.get("id").cloned()).collect();
            removed = persistence_kit::delete_in_chunks(
                txn.row_store().as_ref(),
                QUEUE_KIT_TABLE_NAME,
                &Self::col("id"),
                &ids,
                Some(&guard),
            )?;
            Ok(())
        }).map_err(storage_err)?;
        Ok(removed)
    }

    // pending_count (telemetry depth probe).
    //
    // COUNT(*) WHERE status = 'new' — a single read, no claim.
    fn pending_count(&self) -> Result<usize, QueueError> {
        let pred = StoragePredicate::Eq(
            Self::col("status"),
            TypedValue::Text("new".to_string()),
        );
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    // ── Stream-scoped drain ──────────────────────

    fn drain_available_for_stream(
        &self,
        stream: &StreamId,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        Ok(self.claim_if_open(Some(stream), limit)?.unwrap_or_default())
    }

    /// Count pending jobs (status = "new") belonging to `stream` only.
    ///
    /// One aggregate over `idx_queuekit_stream (stream_id, status)`; claims nothing.
    fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        let pred = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Self::col("status"),
                TypedValue::Text("new".to_string()),
            ),
            StoragePredicate::Eq(
                Self::col("stream_id"),
                TypedValue::Text(stream.0.clone()),
            ),
        ]);
        self.storage.row_store()
            .count(QUEUE_KIT_TABLE_NAME, Some(&pred))
            .map_err(storage_err)
    }

    // watch(): subscribe to INSERT events on the jobs table, wake on each
    // event, and re-read through drain_available(limit) (SPEC B-3).
    //
    // The observer event is a wake signal only; never trust event payloads
    // as authoritative job data — they may reflect uncommitted state.
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError> {
        let mut events = BTreeSet::new();
        events.insert(StorageEvent::Insert);

        let rx = self.storage.observer()
            .observe(QUEUE_KIT_TABLE_NAME, events)
            .map_err(|e| QueueError::WatcherFailed(e.to_string()))?;

        // Drain anything already present, until empty. The subscription above
        // is taken first, so a job inserted during this drain raises an event
        // the loop below sees (SPEC B-3, attach before the initial drain).
        self.drain_until_empty(&handler)?;

        // Block until the channel closes or handler errors.
        loop {
            match rx.recv() {
                Ok(_) => {
                    // Wake signal received. Re-drain through the claim path until
                    // the queue is empty — NOT once per event. Draining-until-
                    // empty makes watch LOAD-robust: under a burst the observer
                    // may coalesce inserts (fewer events than rows) or a wake may
                    // be dropped while a serializable claim contends with
                    // concurrent inserts; a once-per-event drain would strand the
                    // rows whose wake was coalesced away. Re-draining until empty
                    // on every wake guarantees no committed job is left behind.
                    self.drain_until_empty(&handler)?;
                }
                Err(_) => {
                    // Channel closed — storage shut down, exit cleanly.
                    return Ok(());
                }
            }
        }
    }
}
