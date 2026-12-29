//! `DenseIndex` for `MIHIndex`.

use super::*;

impl DenseIndex for MIHIndex {
    fn kind(&self) -> IndexKind {
        IndexKind::Mih
    }

    fn build(
        &mut self,
        vectors: &[VectorPayload],
        keys: &[VectorRecordKey],
    ) -> Result<(), SynapseKitError> {
        if vectors.len() != keys.len() {
            return Err(SynapseKitError::InvalidPayload(format!(
                "MIHIndex.build: vectors.len()={} != keys.len()={}",
                vectors.len(), keys.len()
            )));
        }
        // Reset state. Each (item_id, vector_index, model_id) triple gets its own
        // slot; nothing assumes item_id is unique.
        self.slot_keys.clear();
        self.slot_codes.clear();
        self.slot_hashes.clear();
        self.slot_of.clear();
        self.live_count = 0;
        for t in &mut self.tables { t.map.clear(); }

        for (payload, key) in vectors.iter().zip(keys.iter()) {
            let engram = Self::payload_to_engram(payload)?;
            self.append_record(key.clone(), engram);
        }
        Ok(())
    }

    fn search(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Result<Vec<DenseHit>, SynapseKitError> {
        if probe.kind != VectorKind::Binary {
            return Err(SynapseKitError::InvalidPayload(format!(
                "MIHIndex.search: probe.kind must be Binary, got {:?}", probe.kind
            )));
        }
        if !matches!(metric, DenseMetric::Binary(BinaryMetric::Hamming)) {
            return Err(SynapseKitError::InvalidPayload(format!(
                "MIHIndex.search: only Binary(Hamming) is supported; got {:?}", metric
            )));
        }
        if k == 0 { return Ok(vec![]); }
        if self.live_count == 0 { return Ok(vec![]); }

        let probe_engram = Self::payload_to_engram(probe)?;
        Ok(self.knn(&probe_engram, k, filter))
    }

    fn add(
        &mut self,
        key: VectorRecordKey,
        vector: VectorPayload,
    ) -> Result<(), SynapseKitError> {
        if vector.kind != VectorKind::Binary || vector.bytes.len() != 32 {
            return Err(SynapseKitError::InvalidPayload(
                "MIHIndex.add: vector must be Binary with 32 bytes".into()
            ));
        }
        let engram = Self::payload_to_engram(&vector)?;
        // Upsert: if this exact VectorRecordKey is already present, remove the
        // old entry before re-inserting. Two records with the same item_id but
        // different vector_index or model_id are DISTINCT keys and do NOT evict
        // each other here (VectorRecordKey: Eq uses all four fields).
        if let Some(existing) = self.slot_of.get(&key).copied() {
            self.retire_slot(existing);
        }
        self.append_record(key, engram);
        Ok(())
    }

    fn remove(&mut self, key: &VectorRecordKey) -> Result<(), SynapseKitError> {
        // Remove by full VectorRecordKey — only evicts the exact (item_id,
        // vector_index, model_id, model_version) entry, not co-item siblings.
        if let Some(slot) = self.slot_of.get(key).copied() {
            self.retire_slot(slot);
        }
        Ok(())
    }
}
