//! `VectorStore`: reading the rows a commit notification names.

use super::*;

impl VectorStore {
    pub(super) fn queued_commit_address(
        state: &HotState, index: usize, change: &TableChange,
    ) -> Result<Option<(VectorExactKey, i64)>, SynapseKitError> {
        if let Some(values) = &change.values { return Self::commit_address(values).map(Some); }
        if let Some(address) = change.row_key.and_then(|id| state.commit_positions.get(&id).cloned()) {
            return Ok(Some(address));
        }
        if index < state.snapshot_commit_prefix { return Ok(None); }
        Err(SynapseKitError::DecodingFailure("delete notification needs a committed snapshot to resolve its address".into()))
    }

    pub(super) fn serving_notification_rows(
        generations: &GenerationStamp, rows: &[StorageRow],
    ) -> Result<ServingPayloads, SynapseKitError> {
        let mut serving = std::collections::HashMap::new();
        for row in rows {
            let Ok((position, generation)) = Self::commit_address(&row.values) else { continue };
            if generation == generations.get(&position.model_id).copied().unwrap_or(0) {
                let (Ok(payload), Some(TypedValue::Text(version))) = (decode_payload(row), row.get("model_version"))
                else { continue };
                if payload.kind == VectorKind::Binary && payload.as_engram().is_err() { continue; }
                serving.insert(position, (payload, version.clone()));
            }
        }
        Ok(serving)
    }

    pub(super) fn notification_binary_delta(
        state: &HotState, positions: &std::collections::BTreeSet<VectorExactKey>, serving: &ServingPayloads,
    ) -> (Vec<(VectorRecordKey, Vec<u8>)>, Vec<VectorExactKey>) {
        // Inspect the array once for the entire prefix. Duplicate notifications
        // of rows already installed do not append or tombstone resident slots.
        let mut installed = std::collections::HashMap::new();
        {
            let array = state.brute_force_index.array();
            for slot in (0..array.count).filter(|slot| !array.is_tombstoned(*slot)) {
                let key = &array.keys[slot];
                let pos = VectorExactKey::new(key.item_id.clone(), key.vector_index, key.model_id.clone());
                if positions.contains(&pos) {
                    installed.insert(pos, (key.clone(), array.vector_bytes(slot).to_vec()));
                }
            }
        }
        let mut binary = Vec::new();
        let mut retired = Vec::new();
        for pos in positions {
            match serving.get(pos) {
                Some((payload, version)) if payload.kind == VectorKind::Binary => {
                    let record = (VectorRecordKey::new(pos.item_id.clone(), pos.vector_index,
                        pos.model_id.clone(), version.clone()), payload.bytes.clone());
                    if installed.get(pos) != Some(&record) { binary.push(record); }
                }
                _ if installed.contains_key(pos) => retired.push(pos.clone()),
                _ => {}
            }
        }
        (binary, retired)
    }
}
