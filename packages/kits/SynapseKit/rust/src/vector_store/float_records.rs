//! `VectorStore`: reading float records for an index build.

use super::*;

impl VectorStore {
    /// Fetch `model_id`'s serving rows and build its `FloatBruteForceIndex`.
    /// Returns the index with its record count, or `None` when no float rows
    /// exist (an empty index is never cached).
    pub(super) fn build_float_index_from_table(
        &self,
        model_id: &str,
        serving_gen: i64,
    ) -> Result<Option<(FloatBruteForceIndex, u32)>, SynapseKitError> {
        let records = self.fetch_float_records(model_id, serving_gen)?;
        if records.is_empty() {
            return Ok(None);
        }
        let record_count = records.len() as u32;
        let payloads: Vec<VectorPayload> = records.iter().map(|(_, p)| p.clone()).collect();
        let keys: Vec<VectorRecordKey> = records.into_iter().map(|(k, _)| k).collect();
        let mut index = FloatBruteForceIndex::new();
        index.build(&payloads, &keys)?;
        Ok(Some((index, record_count)))
    }

    /// Fetch the float32 rows for ONE modelID from the `vectors` table, sorted
    /// by VectorRecordKey natural order, so the scan order is deterministic and matches across
    /// languages. Scoping the fetch to one modelID keeps one model's rows in
    /// one index. A float32 row whose byte count is not `dim × 4` fails
    /// `decode_payload` and is skipped before it reaches the index; the index
    /// relies on the writers' one-dimension-per-model contract for the rest.
    ///
    /// `serving_gen` filters to only the rows that belong to the current serving
    /// generation, excluding any in-flight shadow rows. Pass 0 for models that
    /// have never been swapped (DEFAULT 0 on the `generation` column).
    pub(super) fn fetch_float_records(
        &self,
        model_id: &str,
        serving_gen: i64,
    ) -> Result<Vec<(VectorRecordKey, VectorPayload)>, SynapseKitError> {
        let rows = self
            .storage
            .row_store()
            .query(
                "vectors",
                Some(&StoragePredicate::all(vec![
                    StoragePredicate::Eq(
                        Column::new("vectors", "kind"),
                        TypedValue::Int(VectorKind::Float32.raw()),
                    ),
                    StoragePredicate::Eq(
                        Column::new("vectors", "model_id"),
                        TypedValue::Text(model_id.to_string()),
                    ),
                    // Serving-generation filter: exclude shadow rows (generation ≠ serving).
                    StoragePredicate::Eq(
                        Column::new("vectors", "generation"),
                        TypedValue::Int(serving_gen),
                    ),
                ])),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        // model_id and model_version repeat for every row in a partition.
        // Interning collapses N identical String heap allocations to one
        // shared instance per unique value.
        let mut intern_cache: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let intern = |cache: &mut std::collections::HashMap<String, String>, s: String| -> String {
            if let Some(existing) = cache.get(&s) {
                existing.clone()
            } else {
                cache.insert(s.clone(), s.clone());
                s
            }
        };
        let mut records: Vec<(VectorRecordKey, VectorPayload)> = Vec::with_capacity(rows.len());
        for row in rows {
            let item_id = match row.get("item_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let Some(TypedValue::Int(raw_index)) = row.get("vector_index") else { continue };
            let Ok(vector_index) = u32::try_from(*raw_index) else { continue };
            let raw_model_id = match row.get("model_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let raw_model_version = match row.get("model_version") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let payload = match decode_payload(&row) {
                Ok(p) if p.kind == VectorKind::Float32 => p,
                _ => continue,
            };
            let key = VectorRecordKey::new(
                item_id,
                vector_index,
                intern(&mut intern_cache, raw_model_id),
                intern(&mut intern_cache, raw_model_version),
            );
            records.push((key, payload));
        }
        records.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(records)
    }
}
