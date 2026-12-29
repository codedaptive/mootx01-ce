//! `VectorStore`: the live-count half of sidecar validation.

use super::*;

impl VectorStore {
    /// Compares `live_count`, the sidecar's live slots, with the rows matching
    /// the predicate of `fetch_all_binary_records`: kind Binary AND `gen_pred`.
    ///
    /// The COUNT includes undecodable rows, so it is an upper bound on the rows
    /// the rebuild keeps. At or below `live_count` the COUNT alone decides
    /// (true when equal), without reading a row. Above `live_count` the rows
    /// that `decode_stored_vector_light` keeps (SPEC B-3a) are counted and
    /// compared.
    ///
    /// At equality an undecodable row is not detected: a stale sidecar whose
    /// live count equals decodable plus undecodable rows is accepted, the bound
    /// the COUNT-only warm path accepts.
    pub(super) fn sidecar_count_matches(
        &self,
        gen_pred: &StoragePredicate,
        live_count: usize,
    ) -> Result<bool, SynapseKitError> {
        let pred = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "kind"),
                TypedValue::Int(VectorKind::Binary.raw()),
            ),
            gen_pred.clone(),
        ]);
        let rows = self.storage.row_store();
        let raw = rows
            .count("vectors", Some(&pred))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        if raw <= live_count {
            return Ok(raw == live_count);
        }
        // The columns `decode_stored_vector_light` reads.
        let columns = ["item_id", "vector_index", "model_id", "model_version", "payload", "kind"];
        let mut decodable = 0;
        for row in rows
            .query_projected("vectors", &columns, Some(&pred), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?
        {
            if decode_stored_vector_light(&row)?.is_some() {
                decodable += 1;
            }
        }
        Ok(decodable == live_count)
    }
}
