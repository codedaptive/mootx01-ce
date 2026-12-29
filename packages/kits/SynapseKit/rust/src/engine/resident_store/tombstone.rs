//! `ResidentArrayStore`: tombstones, eager and deferred, and compaction.

use super::*;

impl ResidentArrayStore {
    /// Tombstone the record identified by `key`.
    ///
    /// No-op if `key` is absent. Updates the in-memory array and sidecar.
    pub fn tombstone(&mut self, key: &VectorRecordKey) -> Result<(), SynapseKitError> {
        // The key index names the key's live slots directly: no scan, and no
        // copy of the storage or keys (only the tombstone bits change; a
        // tombstoned slot stays inside its model's run). The array is updated
        // in place, then the sidecar is written from it.
        let slots = match self.ensure_key_index().remove(key) {
            Some(found) => found,
            None => return Ok(()),
        };
        {
            let mut array = self.cell.write();
            for &slot_idx in &slots {
                Self::set_tombstone_bit(&mut array.tombstones, slot_idx);
            }
        }
        // Same sidecar write `persist` performs, but the key index (already
        // updated above) survives: `persist` would drop it and the next
        // delete would rebuild it from every slot.
        Self::write_sidecar(&self.cell.read(), &self.generation_stamp, &self.sidecar_path)?;
        self.sidecar_write_count += 1;
        self.is_dirty = false;

        if self.needs_compaction() {
            self.compact()?;
        }
        Ok(())
    }

    /// Tombstone every record matching any key in `keys` WITHOUT writing.
    ///
    /// The batch counterpart of `tombstone`. Used by `VectorStore` before a
    /// bulk `append_batch` to retire prior slots for replaced keys in one
    /// pass — mirroring the table's ON CONFLICT UPDATE — without N sidecar
    /// rewrites. The append that follows performs the single sidecar write.
    /// No-op if none of the keys are present.
    pub fn tombstone_deferred(&mut self, keys: &std::collections::HashSet<VectorRecordKey>) {
        if keys.is_empty() {
            return;
        }
        let mut slots: Vec<usize> = Vec::new();
        {
            let index = self.ensure_key_index();
            for key in keys {
                if let Some(found) = index.remove(key) {
                    slots.extend(found);
                }
            }
        }
        if slots.is_empty() {
            return;
        }
        {
            // Tombstoned in place: storage, keys and runs are untouched, only
            // the bitset words change.
            let mut array = self.cell.write();
            for &slot_idx in &slots {
                Self::set_tombstone_bit(&mut array.tombstones, slot_idx);
            }
        }
        self.is_dirty = true;
    }

    /// Rewrite the sidecar dropping tombstoned slots and grouping the rest
    /// by model.
    ///
    /// Output is ordered by (model_id, key) (`ResidentVectorArray::compacted`),
    /// one run per model, for deterministic, reproducible compacted output
    /// (arch spec §4.2).
    pub fn compact(&mut self) -> Result<(), SynapseKitError> {
        let compacted = self.cell.read().compacted();
        self.persist(compacted)?;
        Ok(())
    }
}
