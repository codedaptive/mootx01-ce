// references.rs: `CorpusProviderCountsStore::references`, every reference of one generation.

use super::{decode_reference, CorpusProviderCountsStore, PersistedCountsReference};
use crate::error::{CorpusKitError, CorpusKitResult};
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl CorpusProviderCountsStore {
    pub fn references(
        &self,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Vec<PersistedCountsReference>> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_count_references", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        let mut references: Vec<_> = self
            .storage
            .row_store()
            .query(
                "corpus_provider_count_references",
                Some(&predicate),
                &[],
                None,
                None,
            )
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?
            .iter()
            .filter_map(decode_reference)
            .collect();
        references.sort_by(|a, b| {
            (&a.content_id, a.revision, &a.digest).cmp(&(&b.content_id, b.revision, &b.digest))
        });
        Ok(references)
    }
}
