// bitmap_updates.rs: `CorpusIndexStateStore` bit-16 clearing and whole-bitmap updates.

use super::CorpusIndexStateStore;
use crate::error::CorpusKitError;
use crate::index_state_operational::INDEX_BIT_SHARED_ROWS_RETAINED;
use persistence_kit::{Column, IsolationLevel, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

impl CorpusIndexStateStore {
    /// Clear bit 16 (`shared_rows_retained`) on named rows, preserving other bits.
    /// The release sweep calls this once no other consumer claims the family,
    /// so those rows are owed no delete. For non-empty input, the read and write
    /// run in one serializable transaction: a re-ingest
    /// that overwrites the bitmap between a read and a write would otherwise have
    /// its cleared state resurrected as a removed row. Named IDs without bit 16
    /// are left as they are.
    pub fn clear_shared_rows_retained(&self, ids: &[String]) -> Result<(), CorpusKitError> {
        if ids.is_empty() {
            return Ok(());
        }
        persistence_kit::with_transaction::<CorpusKitError>(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| self.clear_shared_rows_retained_into(ids, &txn.row_store()),
            |e| CorpusKitError::StoreUnavailable(e.to_string()),
        )
    }

    /// Clear only bit 16 on distinct matching IDs through the caller's rows, without a transaction.
    /// Empty input does no work; rows with malformed bitmaps are skipped.
    pub(crate) fn clear_shared_rows_retained_into(
        &self,
        ids: &[String],
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        if ids.is_empty() {
            return Ok(());
        }
        // Dedupe before the IN read: `query_in_chunks` needs distinct values.
        let mut seen: HashSet<&str> = HashSet::with_capacity(ids.len());
        let values: Vec<TypedValue> = ids
            .iter()
            .filter(|id| seen.insert(id.as_str()))
            .map(|id| TypedValue::Text(id.clone()))
            .collect();
        let retained = persistence_kit::query_in_chunks(
            rows.as_ref(),
            "corpus_index_state",
            &Column::new("corpus_index_state", "content_id"),
            &values,
            Some(&StoragePredicate::BitmaskAll {
                column: Column::new("corpus_index_state", "operational_bitmap"),
                mask: INDEX_BIT_SHARED_ROWS_RETAINED,
            }),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        for row in &retained {
            let Some(TypedValue::Text(content_id)) = row.get("content_id") else {
                continue;
            };
            let current = match row.get("operational_bitmap") {
                Some(TypedValue::Bitmap(bm)) | Some(TypedValue::Int(bm)) => *bm,
                _ => continue,
            };
            let mut update: BTreeMap<String, TypedValue> = BTreeMap::new();
            update.insert(
                "operational_bitmap".into(),
                TypedValue::Bitmap(current & !INDEX_BIT_SHARED_ROWS_RETAINED),
            );
            rows.update(
                "corpus_index_state",
                update,
                &StoragePredicate::Eq(
                    Column::new("corpus_index_state", "content_id"),
                    TypedValue::Text(content_id.clone()),
                ),
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        }
        Ok(())
    }

    /// Update only the `operational_bitmap` for an existing row.
    /// No-op when the row does not exist.
    pub fn update_bitmap(&self, content_id: &str, bitmap: i64) -> Result<(), CorpusKitError> {
        self.update_bitmap_into(content_id, bitmap, &self.storage.row_store())
    }

    /// Update only an existing checkpoint's bitmap through the caller's rows; absent rows are unchanged.
    pub(crate) fn update_bitmap_into(
        &self,
        content_id: &str,
        bitmap: i64,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert(
            "operational_bitmap".into(),
            TypedValue::Bitmap(bitmap),
        );
        rows.update(
            "corpus_index_state",
            values,
            &StoragePredicate::Eq(
                Column::new("corpus_index_state", "content_id"),
                TypedValue::Text(content_id.to_string()),
            ),
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
