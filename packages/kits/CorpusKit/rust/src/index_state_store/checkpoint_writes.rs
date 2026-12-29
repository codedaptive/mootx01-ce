// checkpoint_writes.rs: `CorpusIndexStateStore` checkpoint advance and soft-remove writes.

use super::CorpusIndexStateStore;
use super::CorpusIndexState;
use crate::error::CorpusKitError;
use crate::index_state_operational::soft_removed_bitmap;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;
use std::sync::Arc;

impl CorpusIndexStateStore {
    /// Upsert the checkpoint for one content ID. Idempotent.
    /// The engine supplies the complete `operational_bitmap`; the store stores it verbatim.
    pub fn advance(&self, state: &CorpusIndexState) -> Result<(), CorpusKitError> {
        self.advance_into(state, &self.storage.row_store())
    }

    /// Transaction-scoped checkpoint write. Queue batches use this to commit
    /// their maintained-counts snapshot and every content/cursor checkpoint in
    /// one last-write transaction.
    pub fn advance_into(
        &self,
        state: &CorpusIndexState,
        row_store: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert(
            "content_id".into(),
            TypedValue::Text(state.content_id.clone()),
        );
        values.insert("revision".into(), TypedValue::Int(state.revision));
        values.insert("digest".into(), TypedValue::Text(state.digest.clone()));
        values.insert("index_version".into(), TypedValue::Int(state.index_version));
        values.insert(
            "applied_cursor".into(),
            match &state.applied_cursor {
                Some(c) => TypedValue::Text(c.clone()),
                None => TypedValue::Null,
            },
        );
        values.insert(
            "updated_at".into(),
            TypedValue::Timestamp(state.updated_at_millis),
        );
        values.insert(
            "operational_bitmap".into(),
            TypedValue::Bitmap(state.operational_bitmap),
        );
        row_store
            .upsert("corpus_index_state", values, &["content_id".to_string()])
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    // MARK: - Soft-remove path

    /// Soft-delete a content row: set `removed=1` and clear all other lifecycle
    /// and coverage bits. The row is retained as a tombstone. When
    /// `shared_rows_retained` is true, bit 16 is also set: the removal left
    /// vector rows in a family another consumer claims, which the release sweep
    /// still owes a delete. No-op when absent.
    pub fn soft_remove(
        &self,
        content_id: &str,
        updated_at_millis: i64,
        shared_rows_retained: bool,
    ) -> Result<(), CorpusKitError> {
        self.soft_remove_into(
            content_id,
            updated_at_millis,
            shared_rows_retained,
            &self.storage.row_store(),
        )
    }

    /// Read and soft-remove an existing checkpoint through the caller's rows, preserving its cursor.
    pub(crate) fn soft_remove_into(
        &self,
        content_id: &str,
        updated_at_millis: i64,
        shared_rows_retained: bool,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<(), CorpusKitError> {
        // Read current row to preserve applied_cursor.
        let existing = self.state_from(content_id, rows)?;
        let Some(existing) = existing else { return Ok(()) };
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("content_id".into(), TypedValue::Text(content_id.to_string()));
        // Reset revision/digest so the idempotence gate fires on re-ingest.
        values.insert("revision".into(), TypedValue::Int(0));
        values.insert("digest".into(), TypedValue::Text(String::new()));
        values.insert("index_version".into(), TypedValue::Int(0));
        values.insert(
            "applied_cursor".into(),
            match &existing.applied_cursor {
                Some(c) => TypedValue::Text(c.clone()),
                None => TypedValue::Null,
            },
        );
        values.insert("updated_at".into(), TypedValue::Timestamp(updated_at_millis));
        // removed=1 (and bit 16 when vector rows were retained for a shared
        // family); all other bits cleared.
        values.insert(
            "operational_bitmap".into(),
            TypedValue::Bitmap(soft_removed_bitmap(shared_rows_retained)),
        );
        rows.upsert("corpus_index_state", values, &["content_id".to_string()])
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }
}
