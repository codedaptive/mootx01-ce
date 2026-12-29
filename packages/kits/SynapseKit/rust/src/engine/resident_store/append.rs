//! `ResidentArrayStore`: single-record appends and the key index.

use super::*;

impl ResidentArrayStore {
    /// Append a new (key, bytes) record to the store.
    ///
    /// Updates the in-memory array and the on-disk sidecar. If the
    /// tombstone ratio exceeds the threshold, `compact()` is called
    /// automatically.
    pub fn append(
        &mut self,
        key: VectorRecordKey,
        bytes: Vec<u8>,
    ) -> Result<(), SynapseKitError> {
        let stride = self.cell.read().stride;
        if bytes.len() != stride {
            return Err(SynapseKitError::InvalidPayload(format!(
                "ResidentArrayStore.append: bytes.len()={} != stride={}",
                bytes.len(),
                stride
            )));
        }

        let new_array = Self::appending_array(&self.cell.read(), key, &bytes);
        self.persist(new_array)?;

        if self.needs_compaction() {
            self.compact()?;
        }
        Ok(())
    }

    /// Append a new (key, bytes) record WITHOUT writing the sidecar.
    ///
    /// The write-behind single-add path. Mutates the in-memory
    /// array and sets `is_dirty`; the caller must `flush()` at a quiesce
    /// point to persist. Crash safety is preserved by the table-rebuild path
    /// (see the module header policy note). Auto-compaction is NOT triggered
    /// here (it would force a write, defeating the deferral); it runs on the
    /// next eager write or after a `flush()`.
    pub fn append_deferred(
        &mut self,
        key: VectorRecordKey,
        bytes: Vec<u8>,
    ) -> Result<(), SynapseKitError> {
        let stride = self.cell.read().stride;
        if bytes.len() != stride {
            return Err(SynapseKitError::InvalidPayload(format!(
                "ResidentArrayStore.append_deferred: bytes.len()={} != stride={}",
                bytes.len(),
                stride
            )));
        }
        self.append_batch_deferred(&[(key, bytes)])
    }

    /// The live slots of every key, built from the array on first use.
    pub(super) fn ensure_key_index(&mut self) -> &mut std::collections::HashMap<VectorRecordKey, Vec<usize>> {
        if self.key_index.is_none() {
            let built = {
                let array = self.cell.read();
                let mut built: std::collections::HashMap<VectorRecordKey, Vec<usize>> =
                    std::collections::HashMap::with_capacity(array.count);
                for idx in 0..array.count {
                    if !array.is_tombstoned(idx) {
                        built.entry(array.keys[idx].clone()).or_default().push(idx);
                    }
                }
                built
            };
            self.key_index = Some(built);
        }
        self.key_index.as_mut().unwrap()
    }
}
