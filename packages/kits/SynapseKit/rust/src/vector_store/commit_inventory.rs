//! `VectorStore`: the address inventory that resolves key-only delete notifications.

use super::*;

impl VectorStore {
    /// Record the logical address of every `vectors` row, once per store and
    /// only while it observes commits; otherwise a no-op.
    ///
    /// A delete notification from SQLite carries only the row id, and the row is
    /// gone when it arrives, so its address must be known before the delete
    /// commits. `ensure_commit_observer` runs this right after subscribing, and
    /// `begin_durable_mutation` runs it before the store's own writes. Takes the
    /// state lock: never call it with that lock held.
    pub(super) fn ensure_commit_inventory_if_observing(&self) -> Result<(), SynapseKitError> {
        let mut state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        if state.commit_receiver.is_none() || state.commit_inventory_taken {
            return Ok(());
        }
        let rows = self.storage.row_store().query_projected(
            "vectors", &["id", "item_id", "vector_index", "model_id", "generation"],
            None, &[], None, None,
        ).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        for row in &rows {
            if let (Some(TypedValue::Uuid(id)), Ok(address)) = (row.get("id"), Self::commit_address(&row.values)) {
                // An id already present keeps its entry: it was recorded from a
                // change observed before this read, and a later change to the id
                // is still queued and records its address when observed.
                state.commit_positions.entry(*id).or_insert(address);
            }
        }
        state.commit_inventory_taken = true;
        Ok(())
    }
}
