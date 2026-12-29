// source_reads.rs: the source id reads `all_source_ids` and `chunk_source_pairs`.

use super::BundleStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::TypedValue;
use substrate_types::AsOfCoordinate;

impl BundleStore {
    /// Return the set of distinct `source_id` values present in the chunks table.
    ///
    /// Used by `reindex_missing` to identify which drawers are already BM25/vector-
    /// indexed so the backfill only enqueues the un-indexed subset. Full-table scan
    /// (no DISTINCT support through the PersistenceKit row abstraction); acceptable
    /// for a maintenance/admin path, not a hot path.
    pub fn all_source_ids(&self, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<std::collections::HashSet<String>> {
        let rows = self
            .storage
            .row_store()
            .query_as_of("chunks", None, &[], None, None, as_of)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut ids = std::collections::HashSet::new();
        for row in &rows {
            if let Some(TypedValue::Text(source_id)) = row.get("source_id") {
                ids.insert(source_id.clone());
            }
        }
        Ok(ids)
    }

    /// Return the `(chunk_uuid, source_id)` pair of every row in the chunks table
    /// whose `id` decodes as a UUID and whose `source_id` is text; a row failing
    /// either decode is skipped.
    /// The query has no predicate and no column list, so it reads full chunk rows,
    /// body text included, and keeps only `id` and `source_id`. Rows for removed
    /// sources are included.
    ///
    /// Used during Corpus::open to warm-load `chunk_source_map`.
    pub fn chunk_source_pairs(&self) -> CorpusKitResult<Vec<(uuid::Uuid, String)>> {
        let rows = self
            .storage
            .row_store()
            .query("chunks", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut pairs = Vec::with_capacity(rows.len());
        for row in &rows {
            // UUID may arrive as .Uuid (InMemory) or .Text (SQLite) — same
            // primitive-tolerance discipline as decode_chunk.
            let uuid = match row.get("id") {
                Some(TypedValue::Uuid(u)) => Some(*u),
                Some(TypedValue::Text(s)) => uuid::Uuid::parse_str(s).ok(),
                _ => None,
            };
            let source_id = match row.get("source_id") {
                Some(TypedValue::Text(s)) => Some(s.clone()),
                _ => None,
            };
            if let (Some(u), Some(s)) = (uuid, source_id) {
                pairs.push((u, s));
            }
        }
        Ok(pairs)
    }
}
