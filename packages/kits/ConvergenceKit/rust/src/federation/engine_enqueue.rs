use super::*;

impl FederationSyncEngine {
    /// Queue a record for the next push explicitly.
    ///
    /// Production wiring auto-populates the outbox by subscribing to the
    /// storage observer at `enable` (see `start_observers`, which `enable`
    /// calls through `enable_steps`). The explicit entry point serves callers that mint
    /// `SyncRecord`s directly (tests, and out-of-band replays that do not
    /// flow through a storage write).
    ///
    /// The entry is durably persisted to `_fed_outbox` unless its key is fenced.
    /// The fence check and coalescing append share one serializable transaction.
    /// Coalescing by (table, row_key) newest-HLC matches the observer path.
    pub fn enqueue(&mut self, record: SyncRecord) -> SyncResult<()> {
        if !self.state.enabled {
            return Err(SyncError::NotEnabled);
        }
        let storage = self.state.storage.as_ref().ok_or(SyncError::NotEnabled)?;
        let payload = serde_json::to_vec(&record).map_err(|e| SyncError::EncodingFailure {
            detail: format!("enqueue: encode SyncRecord: {}", e),
        })?;
        let entry = FedOutboxEntry {
            id: Uuid::new_v4(),
            table_name: record.table.clone(),
            row_key: record.row_key.to_string(),
            hlc_wire: HLC::from(record.hlc).wire_bytes().to_vec(),
            payload,
            enqueued_at: iso8601_utc_now(),
        };
        storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            fed_outbox_append(&*txn.row_store(), &entry, FED_OUTBOX_TABLE)
                .map_err(|e| StorageError::BackendError { underlying: e })
        }).map_err(|e| SyncError::TransportFailure { detail: format!("enqueue: outbox append: {}", e) })?;
        Ok(())
    }
}
