//! `VectorStore`: the most recently filed item ids.

use super::*;

impl VectorStore {
    /// The most recently filed DISTINCT item IDs, newest first.
    ///
    /// The probe-enumeration surface for sweep consumers (the contradiction
    /// hunter, VectorSimilaritySignal): a bounded sweep should examine the
    /// NEWEST content first — new memories are the ones that need
    /// contradiction/association screening against the existing estate, and
    /// a recency window composes with the hunter's `filed_after` watermark.
    /// `find_by_keyword`'s ascending-item_id order is a UUID lottery: a bounded
    /// window over it is static, so newly filed items almost never enter it.
    ///
    /// `limit` counts DISTINCT item IDs (rows are many-per-item); pages the
    /// row query until `limit` IDs are collected or the table is exhausted.
    /// Ties on filed_at break by item_id ascending for determinism.
    pub fn recent_item_ids(&self, limit: usize) -> Result<Vec<String>, SynapseKitError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let _permit = self.admission.ordinary()?;
        let order = vec![
            OrderClause::new(Column::new("vectors", "filed_at"), OrderDirection::Descending),
            OrderClause::new(Column::new("vectors", "item_id"), OrderDirection::Ascending),
        ];
        // Filter to serving-generation rows only — shadow rows are never visible
        // to recent_item_ids before publish. Defaults to generation=0 when no swap
        // has occurred (all rows have DEFAULT 0).
        let serving_pred = self.serving_gen_predicate()?;
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        const PAGE_SIZE: usize = 8192;
        let mut offset = 0usize;
        while out.len() < limit {
            // Project only (item_id, filed_at) — those are the only columns
            // this function reads. SQLite and PostgreSQL push that narrow
            // SELECT down, so the payload blob is not selected, decoded or
            // returned. InMemory uses the trait default: full-row read, then
            // only the named columns are returned. The caching and hashing
            // stores forward the projection.
            // The serving predicate always references `generation`, and
            // `model_id` when the registry has entries; neither is in
            // idx_vectors_filed_at_item (columns: [filed_at, item_id]), so
            // this is not a covering index scan: SQLite must consult the main
            // table row for each candidate to evaluate it.
            let rows = self
                .storage
                .row_store()
                .query_projected(
                    "vectors",
                    &["item_id", "filed_at"],
                    Some(&serving_pred),
                    &order,
                    Some(PAGE_SIZE),
                    Some(offset),
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let page_len = rows.len();
            for row in rows {
                if let Some(TypedValue::Text(item_id)) = row.get("item_id") {
                    if seen.insert(item_id.clone()) && out.len() < limit {
                        out.push(item_id.clone());
                    }
                }
            }
            if page_len < PAGE_SIZE {
                break; // table exhausted
            }
            offset += PAGE_SIZE;
        }
        Ok(out)
    }
}
