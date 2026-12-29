// corpus_content_store.rs: `CorpusDocumentStore`'s `CorpusContentStore` impl, put and remove.

use super::{CorpusDocumentStore, CHANGE_KIND_REMOVE};
use crate::content::{CorpusContentRecord, CorpusContentSource, CorpusContentStore};
use crate::error::CorpusKitError;
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl CorpusContentStore for CorpusDocumentStore {
    fn put(
        &self,
        text: &str,
        id: &str,
        now_millis: i64,
    ) -> Result<CorpusContentRecord, CorpusKitError> {
        // Delegate to put_with_dense_text with None — no dense-composition text.
        // Existing callers see zero behavior change: dense_text is NULL, and
        // effective_dense_text() falls back to the verbatim text.
        self.put_with_dense_text(text, None, id, now_millis)
    }

    fn remove(&self, id: &str, now_millis: i64) -> Result<(), CorpusKitError> {
        let Some(existing) = self.record(id)? else {
            return Ok(());
        };
        self.storage
            .row_store()
            .delete(
                "corpus_documents",
                &StoragePredicate::Eq(
                    Column::new("corpus_documents", "content_id"),
                    TypedValue::Text(id.to_string()),
                ),
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        self.journal(CHANGE_KIND_REMOVE, id, existing.revision, None, now_millis)?;
        Ok(())
    }
}
