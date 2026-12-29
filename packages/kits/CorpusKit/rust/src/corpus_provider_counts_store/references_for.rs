// references_for.rs: `CorpusProviderCountsStore::references_for`, the chunked batch reference read.

use super::{decode_reference, CorpusProviderCountsStore, PersistedCountsReference};
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::HashMap;

impl CorpusProviderCountsStore {
    /// Batch-fetch pending references for a set of canonical identities.
    /// Returns a HashMap keyed by content_id so callers can replace
    /// O(N) individual reference_for calls with a few WHERE…IN queries.
    /// The ids are read in chunks of `IN_LIST_CHUNK_SIZE` per statement
    /// (a drain batch can hold more ids than SQLite binds in one statement)
    /// and the chunks are merged into one map. Empty input returns
    /// immediately without hitting the store.
    pub fn references_for(
        &self,
        model_id: &str,
        model_version: &str,
        content_ids: &[&str],
    ) -> CorpusKitResult<HashMap<String, PersistedCountsReference>> {
        if content_ids.is_empty() {
            return Ok(HashMap::new());
        }
        // Distinct ids: `query_in_chunks` requires them, and a repeated id
        // would otherwise return its row once per chunk it lands in.
        let mut seen = std::collections::HashSet::new();
        let values: Vec<TypedValue> = content_ids
            .iter()
            .filter(|id| seen.insert(**id))
            .map(|id| TypedValue::Text(id.to_string()))
            .collect();
        let generation = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        let rows = persistence_kit::query_in_chunks(
            &*self.storage.row_store(),
            "corpus_provider_count_references",
            &Column::new("corpus_provider_count_references", "content_id"),
            &values,
            Some(&generation),
        )
        .map_err(|error| CorpusKitError::StoreUnavailable(error.to_string()))?;
        let mut result = HashMap::new();
        for row in &rows {
            if let Some(reference) = decode_reference(row) {
                result.insert(reference.content_id.clone(), reference);
            }
        }
        Ok(result)
    }
}
