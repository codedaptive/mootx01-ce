//! `VectorStore`: the commit-notification worker, its test probes, and commit addressing.

use super::*;

impl VectorStore {
    /// Set a hold invoked without the state lock before admission when the worker's check finds eligible work.
    #[doc(hidden)]
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_commit_worker_entry_hold_for_testing(&self, hold: Option<Arc<dyn Fn() + Send + Sync>>) {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_entry_hold = hold;
    }

    /// Observe admission attempts synchronously after the worker's check finds eligible work; true means admitted.
    #[doc(hidden)]
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_commit_worker_admission_probe_for_testing(&self, probe: Option<Arc<dyn Fn(bool) + Send + Sync>>) {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_admission_probe = probe;
    }

    /// Observe the end of each admitted worker tick, after it released the publication lock.
    #[doc(hidden)]
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_commit_worker_tick_probe_for_testing(&self, probe: Option<Arc<dyn Fn() + Send + Sync>>) {
        self.state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_tick_probe = probe;
    }

    /// Subscribe, then take the address inventory. Takes the state lock: never
    /// call it with that lock held.
    pub(super) fn ensure_commit_observer(&self) -> Result<(), SynapseKitError> {
        self.ensure_commit_subscription()?;
        self.ensure_commit_inventory_if_observing()
    }

    /// Subscribe before caller staging and before the first table read that builds
    /// resident state, so every later commit is queued. Reads no table. Takes the state
    /// lock: never call it with that lock held. No worker owns a strong store/storage
    /// reference while waiting; dropping the shutdown sender wakes it immediately.
    pub(super) fn ensure_commit_subscription(&self) -> Result<(), SynapseKitError> {
        let mut shutdown = self.observer_shutdown.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        if state.commit_receiver.is_some() {
            return Ok(());
        }
        let receiver = self.storage.observer().observe("vectors", std::collections::BTreeSet::from([
            StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete,
        ])).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let (stop, stopped) = mpsc::channel();
        let weak_state = Arc::downgrade(&self.state);
        let weak_storage = Arc::downgrade(&self.storage);
        let weak_publication = Arc::downgrade(&self.publication_lock);
        let weak_finished = Arc::downgrade(&self.mutation_finished);
        let hnsw_threshold = self.hnsw_threshold;
        std::thread::Builder::new().name("synapse-commits".into()).spawn(move || {
            // A bounded wait lets the standard synchronous PK receiver be shared
            // with a foreground drain. Publication never waits for worker scheduling.
            while matches!(stopped.recv_timeout(std::time::Duration::from_millis(20)),
                Err(mpsc::RecvTimeoutError::Timeout)) {
                let (Some(state), Some(storage), Some(publication_lock), Some(mutation_finished)) = (
                    weak_state.upgrade(), weak_storage.upgrade(), weak_publication.upgrade(), weak_finished.upgrade(),
                ) else { break };
                // Skip admission when the check finds no eligible receipt work: an
                // idle tick holding a permit would refuse a boundary (B-16e).
                // Later receipts can be picked up by a foreground drain or a later
                // tick; work found here may be drained before admission.
                let pending = {
                    let mut state = state.lock().unwrap_or_else(|p| p.into_inner());
                    let HotState { commit_receiver, commit_inbox, .. } = &mut *state;
                    if let Some(receiver) = commit_receiver {
                        commit_inbox.extend(receiver.try_iter());
                    }
                    Self::commit_work_pending(&state)
                };
                if !pending { continue; }
                #[cfg(any(test, feature = "test-support"))]
                {
                    let hold = state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_entry_hold.clone();
                    if let Some(hold) = hold { hold(); }
                }
                let admission = shadow_admission(&storage);
                let permit = admission.ordinary();
                #[cfg(any(test, feature = "test-support"))]
                {
                    let probe = state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_admission_probe.clone();
                    if let Some(probe) = probe { probe(permit.is_ok()); }
                }
                let Ok(_permit) = permit else { continue };
                let store = VectorStore {
                    admission, state, storage, publication_lock, mutation_finished, hnsw_threshold,
                    observer_shutdown: Mutex::new(None),
                    #[cfg(any(test, feature = "test-support"))]
                    float_scan_page_rows_override: std::sync::atomic::AtomicUsize::new(0),
                };
                if let Err(error) = store.apply_commit_notifications(false) {
                    let mut state = store.state.lock().unwrap_or_else(|p| p.into_inner());
                    Self::mark_publication_owed_locked(&mut state, None);
                    state.commit_error = Some(error);
                }
                #[cfg(any(test, feature = "test-support"))]
                {
                    let probe = store.state.lock().unwrap_or_else(|p| p.into_inner()).commit_worker_tick_probe.clone();
                    if let Some(probe) = probe { probe(); }
                }
            }
        }).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        state.commit_receiver = Some(receiver);
        *shutdown = Some(stop);
        Ok(())
    }

    pub(super) fn commit_address(values: &BTreeMap<String, TypedValue>) -> Result<(VectorExactKey, i64), SynapseKitError> {
        let (Some(TypedValue::Text(item)), Some(TypedValue::Int(index)),
            Some(TypedValue::Text(model)), Some(TypedValue::Int(generation))) = (
            values.get("item_id"), values.get("vector_index"), values.get("model_id"), values.get("generation"),
        ) else {
            return Err(SynapseKitError::DecodingFailure("commit notification has no vector address".into()));
        };
        Ok((VectorExactKey::new(item.clone(), u32::try_from(*index).map_err(|e|
            SynapseKitError::DecodingFailure(e.to_string()))?, model.clone()), *generation))
    }

    pub(super) fn remember_commit_positions(state: &mut HotState, rows: &[StorageRow]) {
        for row in rows {
            if let (Some(TypedValue::Uuid(id)), Ok(address)) = (row.get("id"), Self::commit_address(&row.values)) {
                state.commit_positions.insert(*id, address);
            }
        }
    }

    pub(super) fn stage_shadow_payload_locked(
        state: &mut HotState, model_id: &str, generation: i64, id: Uuid, byte_count: usize,
    ) -> Result<(), SynapseKitError> {
        let history = state.shadow_payload_history.entry(model_id.to_string())
            .or_insert_with(|| ShadowPayloadHistory {
                epoch: 0, generation, pending: std::collections::HashMap::new(),
            });
        if history.generation == generation {
            history.pending.insert(id, i64::try_from(byte_count)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?);
        }
        Ok(())
    }
}
