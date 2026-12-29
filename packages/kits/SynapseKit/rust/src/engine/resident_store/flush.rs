//! `ResidentArrayStore`: flushing deferred work and building the appended array.

use super::*;

impl ResidentArrayStore {
    /// Flush a pending write-behind mutation to the sidecar.
    ///
    /// No-op when the in-memory array already matches the file (`is_dirty`
    /// false). Auto-compaction is evaluated after the flush so deferred
    /// appends still get compacted when the tombstone ratio is high or the
    /// models' runs have scattered.
    pub fn flush(&mut self) -> Result<(), SynapseKitError> {
        if !self.is_dirty {
            return Ok(());
        }
        // Written from the live array under the read lock: no clone of the
        // whole array just to write it out.
        Self::write_sidecar(&self.cell.read(), &self.generation_stamp, &self.sidecar_path)?;
        self.sidecar_write_count += 1;
        self.is_dirty = false;
        if self.needs_compaction() {
            self.compact()?;
        }
        Ok(())
    }

    /// Build a new array that appends one (key, bytes) slot to `base`.
    ///
    /// Shared by `append` and `append_deferred` so both produce
    /// byte-identical layouts. Does not write the sidecar.
    pub(super) fn appending_array(
        base: &ResidentVectorArray,
        key: VectorRecordKey,
        bytes: &[u8],
    ) -> ResidentVectorArray {
        let mut new_storage = base.storage.clone();
        new_storage.extend_from_slice(bytes);
        let mut new_keys = base.keys.clone();
        new_keys.push(key);
        let new_count = new_keys.len();
        let mut new_tombstones = base.tombstones.clone();
        let words_needed = (new_count + 63) / 64;
        while new_tombstones.len() < words_needed {
            new_tombstones.push(0);
        }
        let mut new_partitions = base.model_partitions.clone();
        ResidentVectorArray::extend_partitions(&mut new_partitions, &new_keys, base.count);
        ResidentVectorArray {
            kind: base.kind,
            stride: base.stride,
            count: new_count,
            storage: new_storage,
            keys: new_keys,
            model_partitions: new_partitions,
            tombstones: new_tombstones,
        }
    }
}
