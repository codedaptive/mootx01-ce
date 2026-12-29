// erasure_inventory.rs: live recall sources and canonical held chunks.

use super::{decode_chunk, stored_chunk_id, BundleStore};
use crate::chunk::Chunk;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

impl BundleStore {
    /// Canonical source lookup for ranking admission. Coverage is checked against the
    /// maximum held source frontier before any lane limit or fusion is applied.
    pub(crate) fn recall_sources(&self) -> CorpusKitResult<HashMap<Uuid, String>> {
        let rows = self.storage.row_store();
        let frontiers = crate::erasure_store::folded_in(rows.as_ref())?;
        let mut live = HashMap::new();
        for row in rows.query_projected("chunks", &["id", "source_id", "physical_time", "logical_count", "node_id"], None, &[], None, None)
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))? {
            let id = stored_chunk_id(&row)?;
            let source = match row.get("source_id") {
                Some(TypedValue::Text(source)) => source,
                _ => return Err(CorpusKitError::DecodingFailure("chunks: unreadable source_id".into())),
            };
            let stamp = crate::erasure_store::row_stamp(&row.values);
            if frontiers.get(source).is_some_and(|frontier| stamp.is_none_or(|stamp| stamp <= *frontier)) {
                continue;
            }
            live.insert(id, source.clone());
        }
        Ok(live)
    }

    /// Stored rows used to reactivate a soft-removed source. Never derive state from a
    /// submitted duplicate's text: the held row is write-once and may already be scrubbed.
    pub(crate) fn canonical_chunks_in(rows: &dyn RowStore, submitted: &[Chunk]) -> CorpusKitResult<Vec<Chunk>> {
        let ids: Vec<_> = submitted.iter().map(|chunk| TypedValue::Uuid(chunk.id)).collect();
        let mut canonical = BTreeMap::new();
        for ids in persistence_kit::in_list_chunks(&ids) {
            let predicate = StoragePredicate::In(Column::new("chunks", "id"), ids.to_vec());
            for row in rows.query("chunks", Some(&predicate), &[], None, None)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))? {
                let source = match row.get("source_id") {
                    Some(TypedValue::Text(source)) => source,
                    _ => return Err(CorpusKitError::DecodingFailure("chunks: unreadable source_id".into())),
                };
                if crate::erasure_store::stamp_in(rows, source)?.is_some_and(|frontier|
                    crate::erasure_store::row_stamp(&row.values).is_none_or(|stamp| stamp <= frontier)) { continue; }
                let chunk = decode_chunk(&row).ok_or_else(|| CorpusKitError::DecodingFailure("unreadable canonical chunk".into()))?;
                canonical.insert(chunk.id, chunk);
            }
        }
        Ok(submitted.iter().filter_map(|chunk| canonical.remove(&chunk.id)).collect())
    }
}
