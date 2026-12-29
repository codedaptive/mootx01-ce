// tombstone_reads.rs: `CorpusIndexStateStore` tombstone reads: removed IDs and the sweep's owed IDs.

use super::CorpusIndexStateStore;
use super::shared_rows_retained_predicate;
use crate::error::CorpusKitError;
use crate::index_state_operational::INDEX_BIT_REMOVED;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::HashSet;
use std::sync::Arc;

impl CorpusIndexStateStore {
    /// The subset of `candidates` that are tombstones (`removed` set), read by
    /// content ID with chunked indexed `IN` statements, the same shape as
    /// `active_indexed_content_ids`. Empty input reads nothing. An id with no
    /// checkpoint row is not removed.
    pub fn removed_content_ids(
        &self,
        candidates: &HashSet<String>,
    ) -> Result<HashSet<String>, CorpusKitError> {
        if candidates.is_empty() {
            return Ok(HashSet::new());
        }
        self.removed_content_ids_from(candidates, &self.storage.row_store())
    }

    /// Read candidate tombstone IDs through the caller's rows; empty input reads nothing.
    pub(crate) fn removed_content_ids_from(
        &self,
        candidates: &HashSet<String>,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<HashSet<String>, CorpusKitError> {
        if candidates.is_empty() {
            return Ok(HashSet::new());
        }
        let bitmap = Column::new("corpus_index_state", "operational_bitmap");
        let values: Vec<TypedValue> =
            candidates.iter().map(|id| TypedValue::Text(id.clone())).collect();
        let extra = StoragePredicate::BitmaskAll { column: bitmap, mask: INDEX_BIT_REMOVED };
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

    /// The content IDs of the tombstones the release sweep still owes (removed
    /// and bit 16 both set), ascending.
    pub fn shared_rows_retained_content_ids(&self) -> Result<Vec<String>, CorpusKitError> {
        self.shared_rows_retained_content_ids_from(&self.storage.row_store())
    }

    /// Read removed IDs that retain shared rows through the caller's rows, ascending by ID.
    pub(crate) fn shared_rows_retained_content_ids_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<Vec<String>, CorpusKitError> {
        let predicate = shared_rows_retained_predicate();
        let rows = rows.query(
            "corpus_index_state",
            Some(&predicate),
            &[],
            None,
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut ids: Vec<String> = rows
            .iter()
            .filter_map(|row| match row.get("content_id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            })
            .collect();
        ids.sort();
        Ok(ids)
    }
}
