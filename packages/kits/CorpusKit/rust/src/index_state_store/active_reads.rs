// active_reads.rs: `CorpusIndexStateStore` active-content reads and counts (lexically indexed, not removed).

use super::CorpusIndexStateStore;
use super::CorpusIndexState;
use crate::error::CorpusKitError;
use crate::index_state_operational::{INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::sync::Arc;

impl CorpusIndexStateStore {
    /// The number of checkpoint rows other than `excluded_content_id`, as one
    /// `SELECT COUNT(*)` — no row is read or decoded. Equal to
    /// `all_states()` filtered by `content_id != excluded_content_id`, `.len()`.
    /// The engine passes its feed-cursor sentinel as the exclusion.
    pub fn count_excluding(&self, excluded_content_id: &str) -> Result<usize, CorpusKitError> {
        self.count_excluding_from(excluded_content_id, &self.storage.row_store())
    }

    /// Count raw checkpoint rows other than the excluded ID through the caller's rows, without decoding.
    pub(crate) fn count_excluding_from(
        &self,
        excluded_content_id: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<usize, CorpusKitError> {
        rows.count(
            "corpus_index_state",
            Some(&StoragePredicate::Neq(
                Column::new("corpus_index_state", "content_id"),
                TypedValue::Text(excluded_content_id.to_string()),
            )),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))
    }

    /// Every state row where `is_lexically_indexed() == true` and
    /// `is_removed() == false`. This is the active-content set.
    pub fn active_indexed_states(&self) -> Result<Vec<CorpusIndexState>, CorpusKitError> {
        self.active_indexed_states_from(&self.storage.row_store())
    }

    /// Read lexically indexed, nonremoved checkpoint states through the caller's rows.
    pub(crate) fn active_indexed_states_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<Vec<CorpusIndexState>, CorpusKitError> {
        Ok(self
            .all_states_from(rows)?
            .into_iter()
            .filter(|s| s.is_lexically_indexed() && !s.is_removed())
            .collect())
    }

    /// The subset of `candidates` whose state row is lexically indexed and not
    /// removed: the same membership test as `active_indexed_states`, read by
    /// content ID instead of over the whole table. One indexed `IN` statement
    /// per `IN_LIST_CHUNK_SIZE` candidates, so the cost is the size of
    /// `candidates` and not the size of the index. The feed-cursor sentinel is
    /// never active (zero bitmap).
    pub fn active_indexed_content_ids(
        &self,
        candidates: &std::collections::HashSet<String>,
    ) -> Result<std::collections::HashSet<String>, CorpusKitError> {
        self.active_indexed_content_ids_from(candidates, &self.storage.row_store())
    }

    /// Read candidate IDs whose checkpoints are lexically indexed and nonremoved through the caller's rows.
    pub(crate) fn active_indexed_content_ids_from(
        &self,
        candidates: &std::collections::HashSet<String>,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<std::collections::HashSet<String>, CorpusKitError> {
        let bitmap = Column::new("corpus_index_state", "operational_bitmap");
        let values: Vec<TypedValue> =
            candidates.iter().map(|id| TypedValue::Text(id.clone())).collect();
        let extra = StoragePredicate::And(vec![
            StoragePredicate::BitmaskAll { column: bitmap.clone(), mask: INDEX_BIT_LEXICALLY_INDEXED },
            StoragePredicate::BitmaskNone { column: bitmap, mask: INDEX_BIT_REMOVED },
        ]);
        let rows = persistence_kit::query_in_chunks(
            rows.as_ref(),
            "corpus_index_state",
            &Column::new("corpus_index_state", "content_id"),
            &values,
            Some(&extra),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(rows
            .iter()
            .filter_map(|row| match row.get("content_id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect())
    }

    /// The number of rows where `is_lexically_indexed()` and not
    /// `is_removed()` (the feed-cursor sentinel carries a zero bitmap and is
    /// excluded), as one `SELECT COUNT(*)` — no row is read or decoded.
    /// Equal to `active_indexed_states().len()`.
    pub fn active_indexed_count(&self) -> Result<usize, CorpusKitError> {
        self.active_indexed_count_from(&self.storage.row_store())
    }

    /// Count raw lexically indexed, nonremoved checkpoint rows through the caller's rows, without decoding.
    pub(crate) fn active_indexed_count_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<usize, CorpusKitError> {
        let bitmap = Column::new("corpus_index_state", "operational_bitmap");
        rows.count(
            "corpus_index_state",
            Some(&StoragePredicate::And(vec![
                StoragePredicate::BitmaskAll {
                    column: bitmap.clone(),
                    mask: INDEX_BIT_LEXICALLY_INDEXED,
                },
                StoragePredicate::BitmaskNone { column: bitmap, mask: INDEX_BIT_REMOVED },
            ])),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))
    }
}
