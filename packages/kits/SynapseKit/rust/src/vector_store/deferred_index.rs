//! `VectorStore`: the live-key map and opening and publishing a deferred-index burst.

use super::*;

impl VectorStore {
    /// Enter deferred-index mode for a burst of `add_payloads` writes.
    ///
    /// While active, each `add_payloads` appends to the durable table and the
    /// resident array but defers the MIH + brute-force index rebuild;
    /// `publish_resident_index` rebuilds once at the end. The corpus ingest drain
    /// wraps a drain burst in begin/publish so a bulk import pays ONE index
    /// rebuild instead of one per write (O(N) vs O(N²)). Idempotent. Works with
    /// OR without a sidecar: without one (the current CorpusKit/serve resident
    /// array is memory-only), deferred records accumulate in
    /// `deferred_pending_records` and the single rebuild at publish merges them.
    /// Seed the live-key map from the resident array when none is held. The
    /// map is maintained by every write that goes through the store and
    /// dropped by a rebuild from the table.
    pub(super) fn ensure_live_key_map(state: &mut HotState) {
        if state.deferred_live_keys.is_some() {
            return;
        }
        let arr = state.brute_force_index.array();
        let mut grouped: std::collections::HashMap<VectorExactKey, std::collections::HashSet<VectorRecordKey>> =
            std::collections::HashMap::with_capacity(arr.count);
        for i in (0..arr.count).filter(|&i| !arr.is_tombstoned(i)) {
            let key = arr.keys[i].clone();
            let pos = VectorExactKey::new(key.item_id.clone(), key.vector_index, key.model_id.clone());
            grouped.entry(pos).or_default().insert(key);
        }
        state.deferred_live_keys = Some(grouped);
    }

    pub fn begin_deferred_index(&self) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.ensure_commit_observer()?;
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        if state.deferred_index_active {
            return Ok(());
        }
        self.ensure_index_built_locked(&mut state)?;
        // Seed live keys from the currently-published snapshot so replacement
        // detection across the window is O(batch), not O(N), per call. The map
        // outlives the window: a publish keeps it current and only a write
        // outside a window (the immediate path, a rebuild from the table)
        // drops it, so a run of windows (the span-encode duty, one window per
        // batch) seeds it once rather than scanning the array per window.
        Self::ensure_live_key_map(&mut state);
        state.deferred_pending_records.clear();
        state.deferred_replaced_keys.clear();
        state.deferred_index_dirty = false;
        state.deferred_index_active = true;
        Ok(())
    }

    /// End the deferred window and install its resident snapshot. A failed or
    /// uncertain publication instead rebuilds in its own storage transaction,
    /// retaining the obligation on failure. Success means installed, not scheduled;
    /// it does not acknowledge later commits, which follow through their retained
    /// notifications. Publishing inside the caller's own open transaction is a
    /// caller error, neither detected nor deferred; backend-specific outcomes are
    /// documented in SYNAPSEKIT_INTERFACE.md. Outside that case, recovery reads
    /// committed rows.
    pub fn publish_resident_index(&self) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _publication = self.publication_lock.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let result = (|| {
            self.ensure_commit_observer()?;
            let owed = {
                let mut state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                if let Some(error) = state.commit_error.take() { return Err(error); }
                Self::collect_commit_notifications(&mut state);
                if !state.publication_owed { Self::publish_resident_index_locked(&mut state)?; }
                state.publication_owed
            };
            if owed { self.recover_resident_index()?; }
            self.install_commit_notifications(true)
        })();
        if result.is_err() {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Self::mark_publication_owed_locked(&mut state, None);
        }
        result
    }
}
