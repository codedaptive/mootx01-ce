// state_reads.rs: `CorpusIndexStateStore` single, batched and whole-table checkpoint reads.

use super::CorpusIndexStateStore;
use super::CorpusIndexState;
use crate::error::CorpusKitError;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl CorpusIndexStateStore {
    /// The checkpoint for one content ID, or None when never indexed.
    pub fn state(&self, content_id: &str) -> Result<Option<CorpusIndexState>, CorpusKitError> {
        self.state_from(content_id, &self.storage.row_store())
    }

    /// Read one checkpoint through the caller's rows and count one checkpoint-read statement.
    pub(crate) fn state_from(
        &self,
        content_id: &str,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<Option<CorpusIndexState>, CorpusKitError> {
        self.state_read_statements.fetch_add(1, Ordering::Relaxed);
        let rows = rows.query(
            "corpus_index_state",
            Some(&StoragePredicate::Eq(
                Column::new("corpus_index_state", "content_id"),
                TypedValue::Text(content_id.to_string()),
            )),
            &[],
            Some(1),
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        Ok(rows.first().and_then(|row| Self::decode(content_id, row)))
    }

    /// The checkpoints of `content_ids`, read by content ID: one indexed `IN`
    /// statement per `IN_LIST_CHUNK_SIZE` ids, so a claimed batch costs one
    /// read instead of one per record. Ids with no checkpoint are absent from
    /// the map; each present entry equals what `state` returns for that id.
    pub fn states_for(
        &self,
        content_ids: &[String],
    ) -> Result<HashMap<String, CorpusIndexState>, CorpusKitError> {
        self.states_for_from(content_ids, &self.storage.row_store())
    }

    /// Read distinct checkpoint IDs through the caller's rows and count one statement per IN-list chunk.
    pub(crate) fn states_for_from(
        &self,
        content_ids: &[String],
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<HashMap<String, CorpusIndexState>, CorpusKitError> {
        // `query_in_chunks` needs distinct values (a value in two chunks
        // would come back twice).
        let mut seen: HashSet<&str> = HashSet::with_capacity(content_ids.len());
        let values: Vec<TypedValue> = content_ids
            .iter()
            .filter(|id| seen.insert(id.as_str()))
            .map(|id| TypedValue::Text(id.clone()))
            .collect();
        self.state_read_statements
            .fetch_add(persistence_kit::in_list_chunks(&values).len() as u64, Ordering::Relaxed);
        let rows = persistence_kit::query_in_chunks(
            rows.as_ref(),
            "corpus_index_state",
            &Column::new("corpus_index_state", "content_id"),
            &values,
            None,
        )
        .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut out = HashMap::with_capacity(rows.len());
        for row in &rows {
            let Some(TypedValue::Text(id)) = row.get("content_id") else { continue };
            if let Some(state) = Self::decode(id, row) {
                out.insert(id.clone(), state);
            }
        }
        Ok(out)
    }

    /// Every checkpointed state, ascending by content ID.
    pub fn all_states(&self) -> Result<Vec<CorpusIndexState>, CorpusKitError> {
        self.all_states_from(&self.storage.row_store())
    }

    /// Read all decodable checkpoints through the caller's rows, ascending by content ID.
    pub(crate) fn all_states_from(
        &self,
        rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> Result<Vec<CorpusIndexState>, CorpusKitError> {
        let rows = rows.query("corpus_index_state", None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut out: Vec<CorpusIndexState> = rows
            .iter()
            .filter_map(|row| {
                let content_id = match row.get("content_id") {
                    Some(TypedValue::Text(id)) => id.clone(),
                    _ => return None,
                };
                Self::decode(&content_id, row)
            })
            .collect();
        out.sort_by(|a, b| a.content_id.cmp(&b.content_id));
        Ok(out)
    }
}
