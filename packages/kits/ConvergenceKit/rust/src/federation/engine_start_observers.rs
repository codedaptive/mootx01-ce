//! Over 150 lines: `start_observers` is one method; splitting it would add functions.

use super::*;

impl FederationSyncEngine {
    /// Subscribe to the storage observer and spawn one worker thread per
    /// push-eligible table that maps each observed `TableChange` to a
    /// `SyncRecord` and appends it to the shared outbox.
    ///
    /// This is the production write-capture path. It observes insert, update
    /// and delete on every table whose direction is not `PullOnly`. Pull-only
    /// tables never originate local writes for replication, so they are skipped.
    ///
    /// Each worker waits on its `Receiver<TableChange>` with a bounded
    /// `recv_timeout` and re-checks the shared stop flag each tick, so
    /// `disable` can wake it promptly even when a consumer still holds a
    /// storage handle keeping the observer's senders alive.
    pub(super) fn start_observers(
        &mut self,
        manifest: &SyncManifest,
        storage: &Arc<dyn Storage>,
    ) -> SyncResult<()> {
        // Reset only when starting workers, so a skipped self-join stays cancelled.
        self.state.observer_stop.store(false, Ordering::Release);
        let observer = storage.observer();
        let events: BTreeSet<StorageEvent> =
            [StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]
                .into_iter()
                .collect();

        for table in &manifest.tables {
            // Pull-only tables do not push local writes; skip them.
            if table.direction == SyncDirection::PullOnly {
                continue;
            }
            let rx = observer
                .observe(&table.name, events.clone())
                .map_err(|e| SyncError::TransportFailure { detail: e.to_string() })?;

            // Observer workers write directly to `_fed_outbox` in storage. Each
            // worker gets its own Arc clone so the row_store() handle is
            // independent per thread.
            let worker_storage = Arc::clone(storage);
            let hlc_generator = Arc::clone(&self.state.hlc_generator);
            let stop = Arc::clone(&self.state.observer_stop);
            let schema_version = manifest.schema_version;
            let kit_id = manifest.kit_id.clone();
            // Column projection: capture excluded columns and the PK column from
            // the table declaration so the observer closure can strip them before
            // enqueuing. Cloned at start_observers time; no lock needed.
            let excluded_columns: HashSet<String> = table.excluded_columns.clone();
            let pk_column = table.primary_key_column.clone();
            // Capture conflict_policy for fieldLevelLWW column HLC stamping.
            let conflict_policy = table.conflict_policy;
            let outbound_manifest = manifest.clone();

            let handle = std::thread::spawn(move || {
                // 100ms tick bounds shutdown latency without busy-spinning.
                let tick = Duration::from_millis(100);
                loop {
                    if stop.load(Ordering::Acquire) {
                        return;
                    }
                    match rx.recv_timeout(tick) {
                        Ok(change) => {
                            // Echo suppression (I-10): apply_record uses
                            // upsert_sync/insert_sync/delete_sync, so every
                            // inbound-apply write emits ChangeOrigin::SyncApply.
                            // Discarding those events here prevents re-enqueueing
                            // received records back to the sending peer.
                            // This check is race-free: the origin is stamped at
                            // emit time (inside the storage write), not at consume
                            // time — so there is no TOCTOU window between the write
                            // and the worker processing the event.
                            if change.origin == ChangeOrigin::SyncApply {
                                continue;
                            }
                            // A denial retracts an earlier export (an update becomes
                            // a delete for every peer). An authorizer ERROR is not a
                            // denial: the change is withheld and logged, never
                            // retracted, so a transient failure in the authorizer
                            // cannot delete a row on other devices
                            // (`SyncManifest::outbound_decision`).
                            let observed_table = change.table.clone();
                            let change = match outbound_manifest.outbound_decision(change) {
                                crate::outbound_authorization::OutboundDecision::Send(change) => change,
                                crate::outbound_authorization::OutboundDecision::Withhold => continue,
                                crate::outbound_authorization::OutboundDecision::WithholdAfterError(e) => {
                                    eprintln!("[federation] outbound authorizer failed for {observed_table}; the change is withheld, not retracted: {e:?}");
                                    continue;
                                }
                            };
                            // Column projection: apply outbound strip and
                            // storm-kill before converting to a SyncRecord.
                            let change = outbound_strip_change(change, &excluded_columns, &pk_column);
                            let Some(change) = change else { continue };
                            // Encode the SyncRecord at observe time (not push time)
                            // and append to the durable _fed_outbox side table.
                            // Coalescing by (table_name, row_key) newest-HLC bounds
                            // hot-row growth in high-write workloads.
                            if let Some(record) =
                                change_to_record(change, schema_version, &kit_id, &hlc_generator, conflict_policy)
                            {
                                let payload = match serde_json::to_vec(&record) {
                                    Ok(payload) => payload,
                                    Err(e) => {
                                        let line = format!("[federation] observer: record encoding failed for {}; the change is withheld, not retracted: {e}", record.table);
                                        #[cfg(test)]
                                        OBSERVER_LOG_LINES.lock().unwrap().push(line.clone());
                                        eprintln!("{line}");
                                        continue;
                                    }
                                };
                                let entry = FedOutboxEntry {
                                    id: Uuid::new_v4(),
                                    table_name: record.table.clone(),
                                    row_key: record.row_key.to_string(),
                                    hlc_wire: HLC::from(record.hlc).wire_bytes().to_vec(),
                                    payload,
                                    enqueued_at: iso8601_utc_now(),
                                };
                                // `record.column_hlcs` is the SAME map that was
                                // just JSON-encoded into `entry.payload` for the
                                // wire. For fieldLevelLWW tables this map must
                                // ALSO be persisted locally into
                                // `_fed_sync_meta_cols`, committed atomically with
                                // the outbox append. Without this, a device's own
                                // local write never gains a local column-HLC
                                // baseline: `apply_record`'s fieldLevelLWW gate
                                // then has nothing to compare a later stale
                                // remote edit against, and `field_lww_merge`'s
                                // "no local HLC recorded" fallback lets the
                                // stale remote value win unconditionally.
                                let result = worker_storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                                    let rows = txn.row_store();
                                    // A delayed notification must neither append nor restamp
                                    // metadata after the erasure committed its fence.
                                    if !read_fed_outbound_fences(&*rows, &entry.table_name, &[entry.row_key.clone()])?.is_empty() {
                                        return Ok(());
                                    }
                                    if let Some(columns) = record.column_hlcs.as_ref().filter(|m| !m.is_empty()) {
                                        write_fed_column_hlcs(&rows, &record.table, &record.row_key, columns)
                                            .map_err(box_err_to_storage_err)?;
                                    }
                                    if record.event == SyncEventKind::Delete {
                                        write_fed_tombstone_hlc(&rows, &record.table, &record.row_key, record.hlc.into())
                                            .map_err(box_err_to_storage_err)?;
                                    } else {
                                        write_fed_sync_hlc(&rows, &record.table, &record.row_key, record.hlc.into())
                                            .map_err(box_err_to_storage_err)?;
                                    }
                                    fed_outbox_append(&*rows, &entry, FED_OUTBOX_TABLE)
                                        .map_err(|e| StorageError::BackendError { underlying: e })?;
                                    Ok(())
                                });
                                // Log transaction failures and continue observing. The failed change
                                // is not requeued; push reads only persisted outbox entries.
                                if let Err(e) = result {
                                    eprintln!("[federation] observer: outbox append failed for {}/{}: {}", record.table, record.row_key, e);
                                }
                            }
                        }
                        // Timed out: loop back and re-check the stop flag.
                        Err(RecvTimeoutError::Timeout) => continue,
                        // The observer hub was dropped (storage closed): exit.
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
            self.state.observer_workers.push(handle);
        }
        Ok(())
    }
}
