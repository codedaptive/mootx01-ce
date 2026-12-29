//! `ResidentArrayStore`: batch appends, eager and deferred.

use super::*;

impl ResidentArrayStore {
    /// Append N (key, bytes) records in one pass, writing the sidecar EXACTLY
    /// ONCE at the end.
    ///
    /// The import-scale bulk path. A batch of N records extends
    /// storage, keys, and the tombstone bitset once, rebuilds the partition
    /// index once, and performs a single sidecar write — so a bulk import of
    /// N vectors costs O(batches) sidecar writes, not O(N). Tombstoning of
    /// prior slots for replaced keys is the caller's responsibility.
    pub fn append_batch(
        &mut self,
        records: &[(VectorRecordKey, Vec<u8>)],
    ) -> Result<(), SynapseKitError> {
        if records.is_empty() {
            return Ok(());
        }
        let new_array = {
            let array = self.cell.read();
            let mut new_storage = array.storage.clone();
            new_storage.reserve(records.len() * array.stride);
            let mut new_keys = array.keys.clone();
            new_keys.reserve(records.len());

            // The batch lands grouped by model: it opens at most one run per
            // model however its records interleave.
            for &i in &model_major_order(records, |r| r.0.model_id.as_str()) {
                let (key, bytes) = &records[i];
                if bytes.len() != array.stride {
                    return Err(SynapseKitError::InvalidPayload(format!(
                        "ResidentArrayStore.append_batch: bytes.len()={} != stride={}",
                        bytes.len(),
                        array.stride
                    )));
                }
                new_storage.extend_from_slice(bytes);
                new_keys.push(key.clone());
            }

            let new_count = new_keys.len();
            let mut new_tombstones = array.tombstones.clone();
            let words_needed = (new_count + 63) / 64;
            while new_tombstones.len() < words_needed {
                new_tombstones.push(0);
            }
            let mut new_partitions = array.model_partitions.clone();
            ResidentVectorArray::extend_partitions(&mut new_partitions, &new_keys, array.count);
            ResidentVectorArray {
                kind: array.kind,
                stride: array.stride,
                count: new_count,
                storage: new_storage,
                keys: new_keys,
                model_partitions: new_partitions,
                tombstones: new_tombstones,
            }
        };
        self.persist(new_array)?;

        if self.needs_compaction() {
            self.compact()?;
        }
        Ok(())
    }

    /// Append N (key, bytes) records in one pass WITHOUT writing the sidecar.
    ///
    /// The batch counterpart of `append_deferred`, for a deferred-index
    /// window (`VectorStore::begin_deferred_index` … `publish_resident_index`):
    /// the window's records are appended in place and the sidecar is written
    /// once at `flush()`. In place means the append mutates the array under
    /// the resident cell's write lock, so its buffers grow amortised instead
    /// of being cloned whole for every batch, and a search through an index
    /// that follows the cell sees the array before or after the append; the
    /// run table is extended for the appended keys only. An eager batch
    /// would clone the array and rewrite the sidecar, costing the size of the
    /// array per batch.
    ///
    /// Tombstoning of prior slots for replaced keys is the caller's
    /// responsibility (`tombstone_deferred`). Auto-compaction is not
    /// triggered here; it runs on the next eager write or after `flush()`.
    pub fn append_batch_deferred(
        &mut self,
        records: &[(VectorRecordKey, Vec<u8>)],
    ) -> Result<(), SynapseKitError> {
        if records.is_empty() {
            return Ok(());
        }
        let stride = self.cell.read().stride;
        for (_, bytes) in records {
            if bytes.len() != stride {
                return Err(SynapseKitError::InvalidPayload(format!(
                    "ResidentArrayStore.append_batch_deferred: bytes.len()={} != stride={}",
                    bytes.len(),
                    stride
                )));
            }
        }
        {
            // Appended in place under the write lock: the buffers keep their
            // allocation and grow amortised, and a search through a following
            // index waits for the lock rather than seeing a half-grown array.
            let mut array = self.cell.write();
            let start = array.count;
            array.storage.reserve(records.len() * stride);
            array.keys.reserve(records.len());
            // Grouped by model, as in `append_batch`.
            for &i in &model_major_order(records, |r| r.0.model_id.as_str()) {
                let (key, bytes) = &records[i];
                array.storage.extend_from_slice(bytes);
                array.keys.push(key.clone());
            }
            let new_count = array.keys.len();
            array.count = new_count;
            let words_needed = (new_count + 63) / 64;
            while array.tombstones.len() < words_needed {
                array.tombstones.push(0);
            }
            // Split borrow of two fields of the guarded array.
            let array = &mut *array;
            ResidentVectorArray::extend_partitions(&mut array.model_partitions, &array.keys, start);
            if let Some(index) = self.key_index.as_mut() {
                for idx in start..new_count {
                    index.entry(array.keys[idx].clone()).or_default().push(idx);
                }
            }
        }
        self.is_dirty = true;
        Ok(())
    }
}
