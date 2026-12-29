//! `ResidentArrayStore`: loading the sidecar, rebuilding from records, persisting and snapshots.

use super::*;

impl ResidentArrayStore {
    /// Load (or reload) the sidecar from disk.
    ///
    /// If the file is absent, attempts temp cleanup (see `discard_stale_temp`)
    /// and returns `Ok(())` without changing the
    /// in-memory array. If the file is present but invalid, the
    /// in-memory array is reset to empty (the SQLite table is the
    /// source of truth). Call once at startup before `snapshot()`.
    pub fn load(&mut self) -> Result<(), SynapseKitError> {
        let path = self.sidecar_path.clone();
        if !path.exists() {
            Self::discard_stale_temp(&path);
            return Ok(()); // empty start
        }
        match Self::read_sidecar(&path) {
            Ok((loaded, stamp)) => {
                *self.cell.write() = loaded;
                self.key_index = None;
                self.generation_stamp = stamp;
                self.is_dirty = false; // in-memory array now matches disk
                Ok(())
            }
            Err(e) => {
                // Invalid sidecar (including one at an earlier format version):
                // reset to empty (table is the source of truth).
                let (kind, stride) = self.kind_and_stride();
                *self.cell.write() = ResidentVectorArray::empty(kind, stride);
                self.key_index = None;
                self.generation_stamp = GenerationStamp::new();
                self.is_dirty = false;
                Err(e)
            }
        }
    }

    /// Rebuild the sidecar from a sorted (key, bytes) list built under
    /// `generations`, the serving-generation registry the records were
    /// fetched with; the stamp rides the header so the next open can tell
    /// this array from one built under another generation.
    ///
    /// The slots are laid out grouped by model (stable: the list's order
    /// holds within a model), so callers pass the list in key order and get
    /// each model's slots together in key order. This is the warm-start path
    /// after crash recovery or first open.
    pub fn rebuild_from(
        &mut self,
        records: &[(VectorRecordKey, Vec<u8>)],
        generations: GenerationStamp,
    ) -> Result<(), SynapseKitError> {
        let (kind, stride) = self.kind_and_stride();
        let new_array = Self::build_array(records, kind, stride);
        self.generation_stamp = generations;
        self.persist(new_array)
    }

    /// Persist `new_array` to the sidecar under the current generation stamp
    /// and adopt it as the current array.
    ///
    /// The single internal funnel for every on-disk write: it increments
    /// `sidecar_write_count` (test instrumentation) and clears `is_dirty`
    /// because the in-memory array now matches the file.
    pub(super) fn persist(&mut self, new_array: ResidentVectorArray) -> Result<(), SynapseKitError> {
        Self::write_sidecar(&new_array, &self.generation_stamp, &self.sidecar_path)?;
        *self.cell.write() = new_array;
        self.key_index = None;
        self.sidecar_write_count += 1;
        self.is_dirty = false;
        Ok(())
    }

    /// Return a clone of the current in-memory array.
    ///
    /// Pass to `BruteForceIndex::build` (via the vectors+keys form) to
    /// make it the active scan target. The clone is value-typed and safe
    /// to pass across threads.
    pub fn snapshot(&self) -> ResidentVectorArray {
        self.cell.read().clone()
    }
}
