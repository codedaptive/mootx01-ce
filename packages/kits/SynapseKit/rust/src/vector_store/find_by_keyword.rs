//! `VectorStore`: keyword search over item ids.

use super::*;

impl VectorStore {
    /// Coarse keyword pre-filter: returns distinct item IDs whose
    /// `item_id` contains the query as a substring. The query matches
    /// literally: `%`, `_` and `\` in it are ordinary characters, not LIKE
    /// wildcards or escapes (ASCII letters still compare case-insensitively,
    /// per PersistenceKit's LIKE rule). Full BM25 lives in CorpusKit.
    pub fn find_by_keyword(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<String>, SynapseKitError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        // Empty query would become LIKE '%%', scanning every row — fail-safe: return
        // empty immediately. No caller depends on empty-query-returns-all (confirmed).
        if query.is_empty() {
            return Ok(Vec::new());
        }
        // `limit` counts DISTINCT item IDs: the vectors table holds many rows per
        // item (binary and float per model slot), so limiting rows would shrink the
        // probe window by that factor. Page the row query until `limit` distinct IDs
        // are collected or the table is exhausted.
        // The query is escaped with `\` so its `%`, `_` and `\` match
        // themselves; only the surrounding `%` act as wildcards.
        let _permit = self.admission.ordinary()?;
        let pattern = format!("%{}%", escape_like_literal(query, '\\'));
        // AND with serving-generation predicate so shadow rows are never visible
        // to keyword search before publish. serving_gen_predicate() handles the
        // multi-model case and defaults to generation=0 when no swap has occurred.
        let serving_pred = self.serving_gen_predicate()?;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::LikePattern(Column::new("vectors", "item_id"), pattern, Some('\\')),
            serving_pred,
        ]);
        let order = vec![OrderClause::new(
            Column::new("vectors", "item_id"),
            OrderDirection::Ascending,
        )];
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        const PAGE_SIZE: usize = 8192;
        let mut offset = 0usize;
        while out.len() < limit {
            // Project only `item_id` — payload blobs are irrelevant here and
            // can be enormous on rich estates. `query_projected` is honoured
            // per backend. SQLite and PostgreSQL push a narrow SELECT of the
            // item_id column into the query, so the payload is not selected,
            // decoded or returned. InMemory uses the trait default: it reads
            // the full row through `query`, then drops every unnamed column,
            // so only item_id is returned. The caching and hashing stores
            // forward the projection.
            let rows = self
                .storage
                .row_store()
                .query_projected(
                    "vectors",
                    &["item_id"],
                    Some(&predicate),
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

        let count = out.len();
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("kit".to_string(), "SynapseKit".to_string());
            StatSample::metric(
                "synapsekit.search.keyword_result_count".to_string(),
                count as f64,
                tags,
                ts,
            )
        });

        Ok(out)
    }
}
