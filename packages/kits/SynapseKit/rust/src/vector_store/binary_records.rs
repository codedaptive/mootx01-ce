//! `VectorStore`: binary records, and index selection.

use super::*;

impl VectorStore {
    /// Fetch serving-generation binary rows from the `vectors` table once,
    /// sorted by VectorRecordKey natural order.
    ///
    /// Constrains to `kind = Binary AND <gen_pred>` so that rows written under
    /// an active shadow generation are excluded from the resident binary index.
    /// A resident index rebuild while a shadow is in flight must not load
    /// shadow-generation vectors, which are neither at the serving generation nor
    /// yet published.
    ///
    /// `gen_pred` must be the caller's serving-generation predicate, built from
    /// the durable `vector_generations` registry via `serving_gen_predicate_core`
    /// (or `build_serving_gen_predicate`). It is passed in rather than derived
    /// here because both callers already hold the state mutex. It must NOT be
    /// derived from the in-memory serving-generation cache: that cache is empty
    /// on a fresh reopen, which would collapse the predicate to `generation = 0`
    /// and build the resident binary index from no rows at all once a swap has
    /// advanced the serving generation past 0.
    pub(super) fn fetch_all_binary_records(
        &self,
        gen_pred: &StoragePredicate,
    ) -> Result<Vec<(VectorRecordKey, Vec<u8>)>, SynapseKitError> {
        let pred = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "kind"),
                TypedValue::Int(VectorKind::Binary.raw()),
            ),
            gen_pred.clone(),
        ]);
        let rows = self
            .storage
            .row_store()
            .query("vectors", Some(&pred), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        let mut records: Vec<(VectorRecordKey, Vec<u8>)> = Vec::with_capacity(rows.len());
        for row in rows {
            if let Some(sv) = decode_stored_vector_light(&row)? {
                records.push(sv);
            }
        }

        // Sort by key so the partition index is deterministic.
        records.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(records)
    }

    /// Extract live (non-tombstoned) payloads and keys from a ResidentVectorArray.
    ///
    /// Helper for building both indexes from an array snapshot. Returns
    /// parallel (payloads, keys) vecs suitable for `DenseIndex::build`.
    pub(super) fn array_to_payloads_keys(
        array: &crate::engine::resident::ResidentVectorArray,
    ) -> (Vec<VectorPayload>, Vec<VectorRecordKey>) {
        let mut payloads: Vec<VectorPayload> = Vec::new();
        let mut keys: Vec<VectorRecordKey> = Vec::new();
        for slot_idx in 0..array.count {
            if array.is_tombstoned(slot_idx) {
                continue;
            }
            let bytes = array.vector_bytes(slot_idx).to_vec();
            payloads.push(VectorPayload {
                kind: VectorKind::Binary,
                dim: 256,
                bytes,
                scale: None,
            });
            keys.push(array.keys[slot_idx].clone());
        }
        (payloads, keys)
    }

    /// Update `is_mih_active` based on `live_binary_count` vs `mih_threshold`.
    ///
    /// Promotes to MIH when count reaches threshold; demotes when it falls
    /// below.
    pub(super) fn select_index(state: &mut HotState) {
        let use_mih = state.live_binary_count >= state.mih_threshold;
        if use_mih && !state.is_mih_active {
            state.is_mih_active = true;
        } else if !use_mih && state.is_mih_active {
            state.is_mih_active = false;
        }
    }
}
