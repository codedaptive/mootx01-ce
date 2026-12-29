// chunk_listing.rs: the whole-table chunk reads: count, every chunk in stamp order, and the live-chunk budget read.

use super::{decode_chunk, stored_chunk_id, BundleStore};
use crate::chunk::Chunk;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::store_unavailable::store_unavailable;
use persistence_kit::TypedValue;
use substrate_types::AsOfCoordinate;

impl BundleStore {
    // as_of accepted for API parity but not forwarded: RowStore::count has no
    // as_of variant. Count includes all rows regardless of snapshot coordinate.
    pub fn count(&self, _as_of: Option<AsOfCoordinate>) -> CorpusKitResult<usize> {
        self.storage
            .row_store()
            .count("chunks", None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))
    }

    /// Every chunk in stamp order (`hlc_order`).
    pub fn all_chunks(&self, as_of: Option<AsOfCoordinate>) -> CorpusKitResult<Vec<Chunk>> {
        let rows = self
            .storage
            .row_store()
            .query_as_of("chunks", None, &Self::hlc_order(), None, None, as_of)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(rows.iter().filter_map(decode_chunk).collect())
    }

    /// Read at most `limit` live chunks, excluding covered rows and suppressed sources
    /// before applying the budget. Stamp-ordered pages continue until enough live rows
    /// survive or the canonical table is exhausted.
    pub fn active_chunks_limited(
        &self,
        limit: usize,
        removed_source_ids: &std::collections::HashSet<String>,
    ) -> CorpusKitResult<Vec<Chunk>> {
        let allowed = self.recall_sources()?;
        let order = Self::hlc_order();
        let row_store = self.storage.row_store();
        // Coverage and source suppression precede the budget. A page of covered rows
        // cannot consume the caller's allowance or become an empty training document.
        let page_size = persistence_kit::IN_LIST_CHUNK_SIZE;
        let mut kept = Vec::new();
        let mut offset = 0usize;
        while kept.len() < limit {
            let page = row_store
                .query_as_of("chunks", None, &order, Some(page_size), Some(offset), None)
                .map_err(|e| store_unavailable("active chunks page read", e))?;
            for row in &page {
                if !allowed.contains_key(&stored_chunk_id(row)?) { continue; }
                if let Some(TypedValue::Text(source)) = row.get("source_id") {
                    if removed_source_ids.contains(source) {
                        continue;
                    }
                }
                if let Some(chunk) = decode_chunk(row) {
                    kept.push(chunk);
                    if kept.len() == limit {
                        break;
                    }
                }
            }
            if page.len() < page_size {
                break;
            }
            offset += page_size;
        }
        Ok(kept)
    }
}
