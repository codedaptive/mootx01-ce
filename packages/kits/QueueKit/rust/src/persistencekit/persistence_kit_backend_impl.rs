// impl PersistenceKitBackend: kept whole, one inherent impl block (mount, schema, claim, decode, session completion, reclaim, release) over the backend's storage (S-535).

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::{IsolationLevel, StoragePredicate, TypedValue};
use persistence_kit::storage::{Storage, StorageTransaction};
use persistence_kit::types::{Column, StorageRow};

use crate::backend::{CLAIM_GATE_RETRY_INTERVAL, DEFAULT_CLAIM_BATCH_LIMIT};
use crate::error::QueueError;
use crate::refused_log;
use crate::job::{hlc_key, ArtifactRef, Job, JobId, ObservationStatus, SessionId, StreamId};

use super::{storage_err, PersistenceKitBackend, QueueKitSchema, QUEUE_KIT_TABLE_NAME};

impl PersistenceKitBackend {
    /// Mount the backend on `storage`, which must already carry the QueueKit
    /// declaration: [`PersistenceKitBackend::open_schema`] (create) or
    /// `storage.open_existing(&QueueKitSchema::declaration())` (attach) on this
    /// same instance. Mounting does no row operation, so an undeclared instance is
    /// not detected here; its first row operation is refused as `WriteFailed`
    /// (write, write_batch) or `BackendUnavailable` (every other operation).
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        PersistenceKitBackend { storage, claim_gate: None }
    }

    /// Declare the QueueKit schema on `storage` by calling
    /// `storage.open(&QueueKitSchema::declaration())`, which creates the table
    /// and indices when absent. This is the create form of the opening contract;
    /// a storage instance attaching to a table another opener created calls
    /// `storage.open_existing(&QueueKitSchema::declaration())` instead. The
    /// declaration holds for this instance only. A storage failure maps to
    /// `QueueError::BackendUnavailable`.
    pub fn open_schema(storage: &dyn Storage) -> Result<(), QueueError> {
        let schema = QueueKitSchema::declaration();
        storage.open(&schema).map_err(storage_err)
    }

    pub(super) fn claim(
        &self,
        stream: Option<&StreamId>,
        limit: usize,
    ) -> Result<Vec<(Job, SessionId)>, QueueError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let session = SessionId(uuid::Uuid::new_v4().to_string().to_lowercase());
        let mut claimed: Vec<(Job, SessionId)> = Vec::new();

        let status_new = StoragePredicate::Eq(
            Self::col("status"),
            TypedValue::Text("new".to_string()),
        );
        let selection = match stream {
            Some(stream) => StoragePredicate::And(vec![
                status_new.clone(),
                StoragePredicate::Eq(
                    Self::col("stream_id"),
                    TypedValue::Text(stream.0.clone()),
                ),
            ]),
            None => status_new.clone(),
        };

        self.storage.transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
            claimed.clear();
            let rows = txn
                .row_store()
                .query(QUEUE_KIT_TABLE_NAME, Some(&selection), &Self::claim_key_order(), Some(limit), None)?;
            if rows.is_empty() {
                return Ok(());
            }

            let ids: Vec<TypedValue> = rows.iter().filter_map(|row| row.get("id").cloned()).collect();
            let mut update_vals = BTreeMap::new();
            update_vals.insert("status".to_string(), TypedValue::Text("cur".to_string()));
            update_vals.insert("session_id".to_string(), TypedValue::Text(session.0.clone()));
            persistence_kit::update_in_chunks(
                txn.row_store().as_ref(),
                QUEUE_KIT_TABLE_NAME,
                &update_vals,
                &Self::col("id"),
                &ids,
                Some(&status_new),
            )?;

            let won = persistence_kit::query_in_chunks(
                txn.row_store().as_ref(),
                QUEUE_KIT_TABLE_NAME,
                &Self::col("id"),
                &ids,
                Some(&StoragePredicate::Eq(
                    Self::col("session_id"),
                    TypedValue::Text(session.0.clone()),
                )),
            )?;
            claimed = Self::decode_claimed(&won, &session, txn)?;
            Ok(())
        }).map_err(storage_err)?;

        claimed.sort_by_key(|(job, _)| hlc_key(&job.submitted_at));

        Ok(claimed)
    }

    pub(super) fn drain_until_empty<F>(&self, handler: &F) -> Result<(), QueueError>
    where
        F: Fn(Job, SessionId) -> Result<(), QueueError> + Send + Sync,
    {
        loop {
            let Some(batch) = self.claim_if_open(None, DEFAULT_CLAIM_BATCH_LIMIT)? else {
                std::thread::sleep(CLAIM_GATE_RETRY_INTERVAL);
                continue;
            };
            if batch.is_empty() {
                return Ok(());
            }
            for (job, session) in batch {
                handler(job, session)?;
            }
        }
    }

    pub(super) fn col(name: &str) -> Column {
        Column::new(QUEUE_KIT_TABLE_NAME, name)
    }

    /// Decode a stored job row, refusing with `QueueError::DecodingFailed`
    /// (whose text names the job id and the column, never the stored text)
    /// any row whose columns do not hold their declared values, or whose
    /// `extensions` text does not parse as a JSON object (QUEUEKIT_SPEC I-6:
    /// extensions are never read as an empty map in its place). Public so
    /// tests can call it.
    pub fn decode_row(row: &StorageRow) -> Result<Job, QueueError> {
        // `id` is the TEXT primary key: only a row written around the backend
        // fails this read (on SQLite a blob or NULL, since TEXT affinity
        // stores a number as text).
        let id = match row.get("id") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Err(QueueError::DecodingFailed("stored job row: column id does not read".to_string())),
        };
        let unreadable = |column: &str| {
            QueueError::DecodingFailed(format!("stored job {id}: column {column} does not read"))
        };
        let stream_id = match row.get("stream_id") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Err(unreadable("stream_id")),
        };
        let phys = match row.get("physical_time") {
            Some(TypedValue::Int(i)) => *i,
            _ => return Err(unreadable("physical_time")),
        };
        let logical = match row.get("logical_count") {
            Some(TypedValue::Int(i)) => *i as i32,
            _ => return Err(unreadable("logical_count")),
        };
        let node = match row.get("node_id") {
            Some(TypedValue::Int(i)) => *i as i32,
            _ => return Err(unreadable("node_id")),
        };
        let priority = match row.get("priority") {
            Some(TypedValue::Int(i)) => *i,
            _ => return Err(unreadable("priority")),
        };
        let payload = match row.get("payload") {
            Some(TypedValue::Blob(b)) => b.clone(),
            _ => return Err(unreadable("payload")),
        };
        let ext_json = match row.get("extensions") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => return Err(unreadable("extensions")),
        };

        use substrate_types::hlc::HLC;
        let hlc = HLC { physical_time: phys, logical_count: logical, node_id: node };

        // The extensions text must parse as a JSON object; anything else is
        // refused, never replaced with an empty map. Parsed by the wire reader
        // (the first of duplicate keys, the coding-path bound counted from the
        // stored object, QUEUEKIT_SPEC I-6).
        let extensions = crate::wire_read::extensions_from_text(&ext_json, 0)
            .map_err(|e| QueueError::DecodingFailed(format!(
                "stored job {id}: column extensions does not read as a JSON object ({:?})",
                e.classify()
            )))?;

        Ok(Job {
            id: JobId(id),
            stream_id: StreamId(stream_id),
            submitted_at: hlc,
            priority,
            payload,
            extensions,
        })
    }

    /// Decode the rows a drain just claimed under `session`, inside the
    /// claim's own transaction. A row that decodes is handed out. A row
    /// refused with `DecodingFailed` (for example, extensions text that does
    /// not parse) is already claimed, so it is retired in the same
    /// transaction: status "done", signal_status "blocked", no artifacts, its
    /// stored values kept as they are. The Filesystem backend handles the same
    /// refusal differently: it renames the file into `done/` and writes no
    /// signal and no status. If that rename fails, the file stays in `cur/`
    /// after an all-streams claim, or in `new/` on a stream-scoped drain.
    /// Here the failed state is recorded on the retired row. It is never
    /// handed out, a second drain does not see it, and
    /// `reclaim_in_flight_for_stream` (which resets only "cur") cannot re-run
    /// it. The drain does not fail for it (§6, Decode), so one bad row never
    /// strands the batch. The refusal is logged to stderr through
    /// `refused_log` with the escaped job id only, never the stored text; the
    /// retired row is where the failed state is recorded.
    fn decode_claimed(
        rows: &[StorageRow],
        session: &SessionId,
        txn: &dyn StorageTransaction,
    ) -> persistence_kit::error::StorageResult<Vec<(Job, SessionId)>> {
        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            match Self::decode_row(row) {
                Ok(job) => out.push((job, session.clone())),
                Err(_) => {
                    // Guarded on the row's stored `id` value exactly as read
                    // (an empty or non-text id is retired too, never left in
                    // "cur" to loop through a reclaim; SQL NULL is matched with
                    // IS NULL), this call's session and "cur", so it touches
                    // only the rows this claim took.
                    let id_guard = match row.get("id") {
                        None | Some(TypedValue::Null) => StoragePredicate::IsNull(Self::col("id")),
                        Some(stored) => StoragePredicate::Eq(Self::col("id"), stored.clone()),
                    };
                    let mut values = BTreeMap::new();
                    values.insert("status".to_string(), TypedValue::Text("done".to_string()));
                    values.insert(
                        "signal_status".to_string(),
                        TypedValue::Text(ObservationStatus::Blocked.raw().to_string()),
                    );
                    values.insert("artifacts".to_string(), TypedValue::Text("[]".to_string()));
                    let guard = StoragePredicate::And(vec![
                        id_guard,
                        StoragePredicate::Eq(Self::col("session_id"), TypedValue::Text(session.0.clone())),
                        StoragePredicate::Eq(Self::col("status"), TypedValue::Text("cur".to_string())),
                    ]);
                    // The retire reports what it did (B-6, R-68): zero rows
                    // means the guard matched nothing and the row is still in
                    // "cur", reported and never logged as retired. Either way
                    // the row is not handed out. The line names the stored id,
                    // escaped, never the stored text.
                    let retired = txn.row_store().update(QUEUE_KIT_TABLE_NAME, values, &guard)?;
                    let text_id = match row.get("id") {
                        Some(TypedValue::Text(id)) => Some(id.as_str()),
                        _ => None,
                    };
                    refused_log::write(&refused_log::refused_row_line(text_id, retired > 0));
                }
            }
        }
        Ok(out)
    }

    /// Encode ArtifactRef list to JSON text for storage.
    pub(super) fn encode_artifacts(artifacts: &[ArtifactRef]) -> Result<String, QueueError> {
        let arr: Vec<serde_json::Value> = artifacts.iter().map(|a| {
            let mut m = serde_json::Map::new();
            m.insert("type".to_string(), serde_json::Value::String(a.type_tag().to_string()));
            m.insert("value".to_string(), serde_json::Value::String(a.value().to_string()));
            serde_json::Value::Object(m)
        }).collect();
        serde_json::to_string(&serde_json::Value::Array(arr))
            .map_err(|e| QueueError::WriteFailed(e.to_string()))
    }

    /// Complete EVERY in-flight ("cur") job claimed under `session` in one pass,
    /// flipping them to terminal `status`. Returns the number completed.
    ///
    /// The single-pass twin of the session-batched `drain_available` claim: a
    /// drain worker that claimed a whole batch under one session retires the
    /// whole batch with ONE guarded bulk update instead of N per-job `complete`
    /// calls (each an O(N) predicate scan, so O(N²) per batch). Artifacts are
    /// empty: the batch fast path carries none; a job that needs artifacts uses
    /// per-job `complete`.
    ///
    /// Inherent (not on `QueueBackend`): only the PersistenceKit backend drives
    /// the encode drain, and the concrete handle is held there — keeping it off
    /// the trait avoids forcing the optimization onto every backend. The guard is
    /// status="cur" so any job already completed individually is untouched, as
    /// is a claimed job the drain refused as undecodable (the claim retired it
    /// to "done"/"blocked" before handing the batch out).
    pub fn complete_session(
        &self,
        session: &SessionId,
        status: ObservationStatus,
    ) -> Result<usize, QueueError> {
        if !status.is_terminal() {
            return Err(QueueError::InvalidTerminalStatus(status.raw().to_string()));
        }
        let artifacts_text = Self::encode_artifacts(&[])?;
        let mut affected: usize = 0;
        self.storage.transaction(IsolationLevel::Serializable, &mut |txn: &dyn StorageTransaction| {
            let mut update_vals = BTreeMap::new();
            update_vals.insert("status".to_string(), TypedValue::Text("done".to_string()));
            update_vals.insert("signal_status".to_string(), TypedValue::Text(status.raw().to_string()));
            update_vals.insert("artifacts".to_string(), TypedValue::Text(artifacts_text.clone()));
            let guard = StoragePredicate::And(vec![
                StoragePredicate::Eq(Self::col("session_id"), TypedValue::Text(session.0.clone())),
                StoragePredicate::Eq(Self::col("status"), TypedValue::Text("cur".to_string())),
            ]);
            affected = txn.row_store().update(QUEUE_KIT_TABLE_NAME, update_vals, &guard)?;
            Ok(())
        }).map_err(storage_err)?;
        Ok(affected)
    }

    /// Reset every in-flight ("cur") job for `stream` back to "new",
    /// clearing the `session_id` so the next `drain_available_for_stream` call
    /// re-claims and re-drives them. Returns the count of reclaimed rows.
    ///
    /// # Safety
    ///
    /// Must ONLY be called when the caller has JUST successfully acquired the
    /// stream's `DrainLease` via `try_acquire`. Acquisition succeeds when the
    /// prior lease is absent, expired (heartbeat older than the 15 s TTL), held
    /// by an exited process, or already held by this drainer (the same owner
    /// token). Every "cur" row for this stream therefore belongs to a drainer
    /// that is gone or has stopped heartbeating, or to this drainer, whose own
    /// in-flight jobs go back to "new". It never takes a "cur" job from under
    /// another drainer that keeps its lease fresh: `try_acquire` refuses while
    /// another live drainer holds a fresh lease.
    ///
    /// Idempotent and crash-safe: reclaimed jobs land in "new", are re-drained,
    /// and re-ingested. Ingest is content-addressed, so re-processing a reclaimed
    /// job is harmless (AT-LEAST-ONCE guarantee).
    ///
    /// Stream-scoped: only this stream's "cur" rows are reset; other streams'
    /// rows are never touched. This mirrors the stream isolation of
    /// `drain_available_for_stream` (recall-driven dreaming: one per-estate queue,
    /// per-stream drainers).
    pub fn reclaim_in_flight_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError> {
        self.return_claimed_to_new(StoragePredicate::Eq(
            Self::col("stream_id"),
            TypedValue::Text(stream.0.clone()),
        ))
    }

    /// Return the named claimed ("cur") jobs to the pending ("new") frontier,
    /// clearing their `session_id`, so the next `drain_available_for_stream`
    /// claims them again. Returns the number of rows moved.
    ///
    /// This is the drainer's own "not now" reply: a job whose work could not
    /// be attempted for a transient reason (a busy store) goes back to the
    /// frontier instead of being completed, so it is neither lost nor
    /// terminal. Unlike `reclaim_in_flight_for_stream` it needs no lease
    /// proof: it moves only the ids the caller names, and only while they
    /// are still "cur" — a job already completed ("done") or never claimed is
    /// untouched, so a repeated call is a no-op. The HLC columns are left as
    /// submitted, so a released job keeps its original claim order.
    ///
    /// Ids are released in chunks of `RELEASE_CHUNK` so the IN list stays
    /// under SQLite's bound-variable limit on a very large drained batch.
    pub fn release_jobs(&self, ids: &[JobId]) -> Result<usize, QueueError> {
        const RELEASE_CHUNK: usize = 500;
        let mut released: usize = 0;
        for chunk in ids.chunks(RELEASE_CHUNK) {
            let id_values: Vec<TypedValue> = chunk
                .iter()
                .map(|id| TypedValue::Text(id.0.clone()))
                .collect();
            released += self.return_claimed_to_new(StoragePredicate::In(Self::col("id"), id_values))?;
        }
        Ok(released)
    }
}
