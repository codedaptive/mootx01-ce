// indexed_item_ids.rs: Probe inverted-index membership by item id.

use super::InvertedIndexStore;
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{in_list_chunks, Column, StoragePredicate, TypedValue};
use std::collections::BTreeSet;

impl InvertedIndexStore {
    /// Return the subset of `among` with a document length. Every posting write
    /// also records a length, so this lookup needs no term-frequency reads.
    pub(crate) fn indexed_item_ids(&self, among: &[String]) -> CorpusKitResult<BTreeSet<String>> {
        let mut indexed = BTreeSet::new();
        let rows = self.storage.row_store();
        let ids: Vec<_> = among.iter().cloned().map(TypedValue::Text).collect();
        for batch in in_list_chunks(&ids) {
            let predicate = StoragePredicate::In(Column::new("iix_doclens", "item_id"), batch.to_vec());
            for row in rows
                .query_projected("iix_doclens", &["item_id"], Some(&predicate), &[], None, None)
                .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?
            {
                let Some(TypedValue::Text(id)) = row.get("item_id") else {
                    return Err(CorpusKitError::DecodingFailure(
                        "iix_doclens: unreadable item_id".into(),
                    ));
                };
                indexed.insert(id.clone());
            }
        }
        Ok(indexed)
    }
}
