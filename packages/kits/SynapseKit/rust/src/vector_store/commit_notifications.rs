//! `VectorStore`: applying queued commit notifications to resident state.

use super::*;

impl VectorStore {
    /// Install committed notifications; failures retain unknown publication debt.
    pub(super) fn apply_commit_notifications(&self, drain_all: bool) -> Result<(), SynapseKitError> {
        let _publication = self.publication_lock.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let result = self.install_commit_notifications(drain_all);
        if result.is_err() {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Self::mark_publication_owed_locked(&mut state, None);
        }
        result
    }

    /// Apply a retained prefix using current committed rows, not event payloads.
    /// A delayed insert therefore cannot resurrect a row a later commit deleted.
    /// The publication lock covers this method; the state lock covers validation
    /// and installation together, but never a gated table read. It installs
    /// nothing while a deferred-index window is open. A change whose address does
    /// not resolve installs a full recovery snapshot, which drops every float lane.
    pub(super) fn install_commit_notifications(&self, drain_all: bool) -> Result<(), SynapseKitError> {
        loop {
            let (revision, count, positions) = {
                let mut state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                Self::collect_commit_notifications(&mut state);
                if !Self::commit_work_pending(&state) { return Ok(()); }
                let count = state.commit_queue.len().min(PAYLOAD_QUERY_ID_CHUNK / 4);
                (state.store_revision, count, Self::queued_positions(&state, count))
            };
            let (registry, rows) = self.read_committed_resident_rows(positions.as_ref())?;
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Self::collect_commit_notifications(&mut state);
            if state.store_revision != revision || state.mutations_open != 0
                || state.deferred_index_active {
                if !drain_all { return Ok(()); }
                continue;
            }
            let Some(positions) = positions else {
                Self::install_recovery_snapshot_locked(&mut state, &registry, &rows)?;
                continue;
            };
            self.apply_committed_notification_rows(&mut state, &registry, &rows, &positions, count)?;
            if !drain_all { return Ok(()); }
        }
    }

    fn queued_positions(state: &HotState, count: usize) -> Option<std::collections::BTreeSet<VectorExactKey>> {
        let mut positions = std::collections::BTreeSet::new();
        for (index, change) in state.commit_queue.iter().take(count).enumerate() {
            match Self::queued_commit_address(state, index, change) {
                Ok(Some((position, _))) => { positions.insert(position); }
                Err(_) if index >= state.snapshot_commit_prefix => return None,
                Ok(None) | Err(_) => {}
            }
        }
        Some(positions)
    }

    pub(super) fn apply_committed_notification_rows(
        &self, state: &mut HotState, registry: &[StorageRow], rows: &[StorageRow],
        positions: &std::collections::BTreeSet<VectorExactKey>, count: usize,
    ) -> Result<(), SynapseKitError> {
        Self::remember_commit_positions(state, rows);
        let generations = Self::generation_stamp_from_rows(registry);
        let serving = Self::serving_notification_rows(&generations, rows)?;
        let (binary, retired) = Self::notification_binary_delta(state, positions, &serving);
        self.mirror_binary_write_behind_locked(state, binary)?;
        Self::retire_binary_positions_locked(state, &retired)?;
        let changes: Vec<_> = state.commit_queue.iter().take(count).cloned().collect();
        let mut written: Vec<ServingFloatRow> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (index, change) in changes.iter().enumerate() {
            let Ok(Some((position, generation))) = Self::queued_commit_address(state, index, change) else { continue };
            if generation != generations.get(&position.model_id).copied().unwrap_or(0) { continue; }
            match change.event {
                StorageEvent::Delete => Self::drop_float_lane_locked(state, &position.model_id),
                StorageEvent::Insert | StorageEvent::Update => if seen.insert(position.clone()) {
                    let row = serving.get(&position).cloned();
                    written.push((position, row));
                },
            }
        }
        Self::apply_serving_float_rows_locked(state, &written, &generations)?;
        // Pop only after every fallible resident update succeeded. Never clear
        // events observed during recovery or appended beyond this prefix.
        state.commit_queue.drain(..count);
        state.snapshot_commit_prefix = state.snapshot_commit_prefix.saturating_sub(count);
        Ok(())
    }
}
