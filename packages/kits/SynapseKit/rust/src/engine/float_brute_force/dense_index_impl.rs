//! `DenseIndex` for `FloatBruteForceIndex`.

use super::*;

impl DenseIndex for FloatBruteForceIndex {
    fn kind(&self) -> IndexKind {
        IndexKind::BruteForce
    }

    /// (Re-)build the index from float32 vectors and their keys.
    ///
    /// Validates every float payload, copies vector bytes into resident
    /// storage, clones keys, and rebuilds the model run table — O(n).
    /// Query performs an exact linear scan over the resident array.
    fn build(
        &mut self,
        vectors: &[VectorPayload],
        keys: &[VectorRecordKey],
    ) -> Result<(), SynapseKitError> {
        // All vectors must be Float32 and have the same byte length.
        if vectors.is_empty() {
            self.array = Some(ResidentVectorArray::empty(VectorKind::Float32, 0));
            return Ok(());
        }
        let stride = vectors[0].bytes.len();
        if !vectors.iter().all(|v| v.kind == VectorKind::Float32 && v.bytes.len() == stride) {
            return Err(SynapseKitError::InvalidPayload(
                "FloatBruteForceIndex.build: all vectors must be Float32 with identical byte length".into(),
            ));
        }
        let storage: Vec<u8> = vectors.iter().flat_map(|v| v.bytes.iter().copied()).collect();
        let count = vectors.len();
        let mut arr = ResidentVectorArray {
            kind: VectorKind::Float32,
            stride,
            count,
            storage,
            keys: keys.to_vec(),
            model_partitions: vec![],
            tombstones: vec![],
        };
        arr.model_partitions = ResidentVectorArray::build_partitions(&arr.keys);
        self.array = Some(arr);
        Ok(())
    }

    /// k-nearest neighbours by a float metric, optionally filtered.
    ///
    /// Performs a complete linear scan. Results sorted by distance
    /// ascending, ties broken by vec_hash then key ascending (SPEC B-6).
    ///
    /// Errors:
    /// - `InvalidPayload` if probe.kind is not Float32
    /// - `InvalidPayload` if metric is not a float metric
    /// - `InvalidPayload` if probe byte length does not match stride
    fn search(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Result<Vec<DenseHit>, SynapseKitError> {
        // Nearest = smaller cosine distance first (the DenseIndex contract).
        // The shared scan-and-rank lives in `search_directed`; `search_farthest`
        // (the anti-similarity sibling) calls it with the opposite direction.
        self.search_directed(probe, metric, k, filter, SearchDirection::Nearest)
    }

    /// Add a single float32 vector record to the index.
    ///
    /// Appends to the existing resident array. The slot is immediately
    /// searchable on the next `search` call.
    ///
    /// Returns `SynapseKitError::InvalidPayload` if `vector.kind` is not
    /// `Float32` or if `vector.bytes.len()` does not match the index's
    /// established stride. A mismatched vector would corrupt the resident
    /// array's flat byte buffer (storage.len() == count * stride) and cause
    /// an out-of-bounds slice on the next search call — the guard surfaces
    /// that as a returned error instead of undefined behaviour.
    fn add(
        &mut self,
        key: VectorRecordKey,
        vector: VectorPayload,
    ) -> Result<(), SynapseKitError> {
        if vector.kind != VectorKind::Float32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "FloatBruteForceIndex.add: vector.kind={:?}; expected Float32",
                vector.kind
            )));
        }
        // First add: establishes the index stride. All subsequent adds must
        // supply a vector whose byte count equals this stride.
        let new_stride = vector.bytes.len();
        let arr = self.array.get_or_insert_with(|| {
            ResidentVectorArray::empty(VectorKind::Float32, new_stride)
        });

        // Dimension guard: a vector whose byte count differs from the
        // established stride would silently corrupt the flat storage buffer.
        if vector.bytes.len() != arr.stride {
            return Err(SynapseKitError::InvalidPayload(format!(
                "FloatBruteForceIndex.add: vector has {} bytes but index \
                 stride={}; all vectors in one index must share the same dimension",
                vector.bytes.len(),
                arr.stride
            )));
        }

        arr.storage.extend_from_slice(&vector.bytes);
        arr.keys.push(key);
        arr.count += 1;
        // Extends the run table for the one new slot rather than rebuilding it.
        ResidentVectorArray::extend_partitions(&mut arr.model_partitions, &arr.keys, arr.count - 1);
        Ok(())
    }

    /// Mark the record identified by key as tombstoned.
    fn remove(&mut self, key: &VectorRecordKey) -> Result<(), SynapseKitError> {
        let arr = match &mut self.array {
            None => return Ok(()),
            Some(a) => a,
        };
        let slot = match arr.keys.iter().position(|k| k == key) {
            None => return Ok(()), // not present: no-op
            Some(i) => i,
        };
        let word = slot / 64;
        let bit  = slot % 64;
        while arr.tombstones.len() <= word {
            arr.tombstones.push(0u64);
        }
        arr.tombstones[word] |= 1u64 << bit;
        Ok(())
    }
}
