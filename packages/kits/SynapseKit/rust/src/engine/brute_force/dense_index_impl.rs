// Over 150 lines: one trait impl block (DenseIndex for BruteForceIndex, 238 lines); a trait impl cannot be split across files without new code.
//! `DenseIndex` for `BruteForceIndex`.

use super::*;

impl DenseIndex for BruteForceIndex {
    fn kind(&self) -> IndexKind {
        IndexKind::BruteForce
    }

    fn build(
        &mut self,
        vectors: &[VectorPayload],
        keys: &[VectorRecordKey],
    ) -> Result<(), SynapseKitError> {
        if vectors.len() != keys.len() {
            return Err(SynapseKitError::InvalidPayload(format!(
                "BruteForceIndex.build: vectors.len()={} != keys.len()={}",
                vectors.len(),
                keys.len()
            )));
        }
        for v in vectors {
            if v.kind != VectorKind::Binary || v.bytes.len() != 32 {
                return Err(SynapseKitError::InvalidPayload(
                    "BruteForceIndex.build: all vectors must be Binary with 32 bytes".into(),
                ));
            }
        }
        // Slots are laid out grouped by model (stable within a model), so each
        // model's records are one run.
        let mut storage = Vec::with_capacity(vectors.len() * 32);
        let mut grouped_keys = Vec::with_capacity(keys.len());
        for &i in &model_major_order(keys, |k| k.model_id.as_str()) {
            storage.extend_from_slice(&vectors[i].bytes);
            grouped_keys.push(keys[i].clone());
        }
        let tombstones = vec![0u64; (vectors.len() + 63) / 64];
        let partitions = ResidentVectorArray::build_partitions(&grouped_keys);
        self.followed = None;
        self.array = ResidentVectorArray {
            kind: VectorKind::Binary,
            stride: 32,
            count: vectors.len(),
            storage,
            keys: grouped_keys,
            model_partitions: partitions,
            tombstones,
        };
        self.live_slots_by_item = None;
        Ok(())
    }

    /// k-nearest binary vectors by Hamming distance (exact linear scan).
    ///
    /// Uses `EngramLib::distances` (I-7) to compute ALL candidate distances
    /// via the substrate kernel, then sorts by `(distance ASC, vec_hash ASC, key ASC)`
    /// and truncates to k. This gives the correct total order regardless of
    /// insertion order.
    fn search(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Result<Vec<DenseHit>, SynapseKitError> {
        if probe.kind != VectorKind::Binary {
            return Err(SynapseKitError::InvalidPayload(format!(
                "BruteForceIndex.search: probe.kind must be Binary, got {:?}",
                probe.kind
            )));
        }
        if !matches!(metric, DenseMetric::Binary(_)) {
            return Err(SynapseKitError::InvalidPayload(format!(
                "BruteForceIndex.search: Lane A only supports binary metrics; got {:?}",
                metric
            )));
        }
        if k == 0 {
            return Ok(vec![]);
        }

        let probe_engram = Self::payload_to_engram(probe)?;
        // One read view of the array serves the whole search: an append to a
        // followed store cannot change what this scan reads.
        let array = self.array();
        let scan = Self::scan_ranges(&array, filter);
        if scan.iter().all(|r| r.is_empty()) {
            return Ok(vec![]);
        }

        // Collect live (non-tombstoned) Engrams and their slot indices.
        let mut engrams: Vec<Engram> = Vec::new();
        let mut slot_indices: Vec<usize> = Vec::new();
        let mut slot_hashes: Vec<u64> = Vec::new();
        for slot_idx in scan.into_iter().flatten() {
            if array.is_tombstoned(slot_idx) {
                continue;
            }
            // Per-slot metadata filter (model_version, etc.)
            let key = &array.keys[slot_idx];
            if let Some(f) = filter {
                if !f.accepts(key) {
                    continue;
                }
            }
            let bytes = array.vector_bytes(slot_idx);
            if let Some(e) = Self::bytes_to_engram(bytes) {
                engrams.push(e);
                slot_indices.push(slot_idx);
                // vec_hash tie key (SPEC B-6): FNV-1a over the stored
                // payload bytes, computed once per accepted slot.
                slot_hashes.push(super::super::fnv1a64(bytes));
            }
        }

        if engrams.is_empty() {
            return Ok(vec![]);
        }

        // --- Delegate ALL set/distance arithmetic to EngramLib (I-7) ---
        // Hamming: EngramLib::distances → SubstrateKernel batch (four-way
        // conformance-gated). Jaccard: engram_lib::
        // jaccard_similarities composes the same conformance-gated
        // primitives (zip4 AND/OR + popcount). We are the oracle because
        // we do no math ourselves.
        let mut all_hits: Vec<(DenseHit, u64)> = if metric == DenseMetric::JACCARD {
            let sims = EngramLib::jaccard_similarities(&probe_engram, &engrams);
            (0..engrams.len())
                .map(|i| {
                    (DenseHit::jaccard(
                        array.keys[slot_indices[i]].clone(),
                        1.0 - sims[i],
                    ), slot_hashes[i])
                })
                .collect()
        } else {
            let distances = EngramLib::distances(&probe_engram, &engrams);
            (0..engrams.len())
                .map(|i| (DenseHit {
                    key: array.keys[slot_indices[i]].clone(),
                    raw_distance: distances[i] as i32,
                    metric,
                }, slot_hashes[i]))
                .collect()
        };

        // Metric-safety note: the i32 comparison is also correct
        // for the Jaccard path: raw_distance holds the f32 distance through
        // DenseHit::encode_float_distance, whose integer order is the float
        // order for every sign.
        // Sort by (distance ASC, vec_hash ASC, VectorRecordKey ASC) — the
        // strict total order of SPEC B-6. vec_hash (FNV-1a content
        // hash) resolves ties identically across estate provisionings; the
        // full VectorRecordKey (item_id, vector_index, model_id,
        // model_version) is the final backstop and disambiguates distinct
        // records sharing an item_id. This is the conformance-gate oracle
        // order that MIH must replicate.
        all_hits.sort_by(|a, b| {
            a.0.raw_distance
                .cmp(&b.0.raw_distance)
                .then(a.1.cmp(&b.1))
                .then(a.0.key.cmp(&b.0.key))
        });

        all_hits.truncate(k);
        Ok(all_hits.into_iter().map(|(h, _)| h).collect())
    }

    fn add(
        &mut self,
        key: VectorRecordKey,
        vector: VectorPayload,
    ) -> Result<(), SynapseKitError> {
        if vector.kind != VectorKind::Binary || vector.bytes.len() != 32 {
            return Err(SynapseKitError::InvalidPayload(
                "BruteForceIndex.add: vector must be Binary with 32 bytes".into(),
            ));
        }

        self.detach();
        // Tombstone any existing slot with the same key (upsert).
        let slots: Vec<usize> = self.live_slots_of_key(&key);
        // Take the array's buffers so the append below grows them in place.
        // Cloning the whole array per add would cost O(n) per record on bulk import.
        let stride = self.array.stride;
        let count = self.array.count;
        let taken = std::mem::replace(&mut self.array, ResidentVectorArray::empty(VectorKind::Binary, stride));
        let ResidentVectorArray { mut storage, mut keys, mut tombstones, mut model_partitions, .. } = taken;
        // A replaced record's old slot stays in its model's run, tombstoned.
        for &slot in &slots {
            Self::set_tombstone_bit(&mut tombstones, slot);
        }
        storage.extend_from_slice(&vector.bytes);
        let new_slot = keys.len();
        let item_id = key.item_id.clone();
        keys.push(key);
        let new_count = keys.len();
        let words_needed = (new_count + 63) / 64;
        while tombstones.len() < words_needed {
            tombstones.push(0);
        }
        ResidentVectorArray::extend_partitions(&mut model_partitions, &keys, count);
        self.array = ResidentVectorArray {
            kind: VectorKind::Binary,
            stride,
            count: new_count,
            storage,
            keys,
            model_partitions,
            tombstones,
        };
        if let Some(map) = self.live_slots_by_item.as_mut() {
            Self::forget_slots(map, &item_id, &slots);
            map.entry(item_id).or_default().push(new_slot);
        }
        // Records of different models added one at a time open a run each;
        // past the bound the array is regrouped so a model-scoped search keeps
        // walking few runs. Compaction renumbers the slots, so the per-item
        // slot map is dropped and rebuilt on its next use.
        if self.array.is_fragmented() {
            self.array = self.array.compacted();
            self.live_slots_by_item = None;
        }
        Ok(())
    }

    fn remove(&mut self, key: &VectorRecordKey) -> Result<(), SynapseKitError> {
        self.detach();
        let slots: Vec<usize> = self.live_slots_of_key(key);
        if slots.is_empty() {
            return Ok(()); // no-op
        }
        // Tombstoned in place: the slot stays inside its model's run.
        for &slot_idx in &slots {
            Self::set_tombstone_bit(&mut self.array.tombstones, slot_idx);
        }
        if let Some(map) = self.live_slots_by_item.as_mut() {
            Self::forget_slots(map, &key.item_id, &slots);
        }
        Ok(())
    }
}
