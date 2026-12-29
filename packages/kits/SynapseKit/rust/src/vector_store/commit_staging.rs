//! `VectorStore`: staging and collecting post-commit notifications.

use super::*;

impl VectorStore {
    pub(super) fn commit_shadow_payload_locked(state: &mut HotState, model_id: &str, generation: i64, id: Uuid) {
        let Some(history) = state.shadow_payload_history.get_mut(model_id) else { return };
        if history.generation != generation { return; }
        if let Some(bytes) = history.pending.remove(&id) {
            *state.shadow_payload_bytes.entry(model_id.to_string()).or_insert(0) += bytes;
        }
    }

    pub(super) fn commit_work_pending(state: &HotState) -> bool {
        !state.publication_owed && !state.deferred_index_active && state.mutations_open == 0
            && !(state.commit_queue.is_empty() && state.commit_inbox.is_empty())
    }

    pub(super) fn collect_commit_notifications(state: &mut HotState) {
        let mut changes: Vec<_> = state.commit_inbox.drain(..).collect();
        if let Some(receiver) = state.commit_receiver.as_ref() {
            changes.extend(receiver.try_iter());
        }
        if changes.is_empty() { return; }
        state.store_revision = state.store_revision.wrapping_add(1);
        for change in &changes { Self::observe_commit_locked(state, change); }
        state.commit_queue.extend(changes);
    }

    pub(super) fn observe_commit_locked(state: &mut HotState, change: &TableChange) {
        let address = match &change.values {
            Some(values) => Self::commit_address(values).ok(),
            None => change.row_key.and_then(|id| state.commit_positions.get(&id).cloned()),
        };
        let Some((position, generation)) = address else {
            // A key-only change to a row whose address is not recorded may touch
            // any model, so every in-flight HNSW rebuild or load abandons its
            // install (SPEC B-13h). The queued change installs through the
            // recovery snapshot (B-3f).
            if change.values.is_none() { Self::bump_all_hnsw_membership(state); }
            return;
        };
        if let Some(id) = change.row_key {
            state.commit_positions.insert(id, (position.clone(), generation));
        }
        if let (StorageEvent::Insert | StorageEvent::Update, Some(values)) = (change.event, &change.values) {
            if let Some(TypedValue::Uuid(id)) = values.get("id") {
                Self::commit_shadow_payload_locked(state, &position.model_id, generation, *id);
            }
        }
        // An unloaded registry cannot distinguish serving from shadow, so bump
        // conservatively. Session-staged writes read the session registry without
        // filling this cache; observation must not read or cache it. Once loaded,
        // only serving-generation changes bump, leaving shadow writes out of the
        // serving lane's install guard.
        if !state.registry_loaded.contains(&position.model_id)
            || generation == state.serving_generations.get(&position.model_id).copied().unwrap_or(0)
        {
            Self::bump_hnsw_membership(state, &position.model_id);
        }
    }

    /// Own gated transaction: no hot-state guard is held while entering PK's gate.
    /// Serializable gives the registry and vector rows one committed snapshot.
    pub(super) fn read_committed_resident_rows(&self, positions: Option<&std::collections::BTreeSet<VectorExactKey>>)
        -> Result<(Vec<StorageRow>, Vec<StorageRow>), SynapseKitError> {
        let mut snapshot = (Vec::new(), Vec::new());
        with_transaction(self.storage.as_ref(), IsolationLevel::Serializable, |txn| {
            let rows = txn.row_store();
            snapshot.0 = rows.query("vector_generations", None, &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let predicate = positions.map(|positions| StoragePredicate::Or(positions.iter().map(|pos|
                row_predicate(&pos.item_id, pos.vector_index, &pos.model_id)).collect()));
            snapshot.1 = rows.query("vectors", predicate.as_ref(), &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Ok(())
        }, |e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(snapshot)
    }

    /// Accumulate scoped debt, with unknown scope dominating until recovery succeeds.
    pub(super) fn mark_publication_owed_locked(state: &mut HotState, models: Option<&[String]>) {
        if !state.publication_owed {
            state.publication_owed_models = models.map(|models| models.iter().cloned().collect());
        } else if let (Some(scope), Some(models)) = (&mut state.publication_owed_models, models) {
            scope.extend(models.iter().cloned());
        } else {
            state.publication_owed_models = None;
        }
        state.publication_owed = true;
    }
}
