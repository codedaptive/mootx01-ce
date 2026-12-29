use super::BasisStore;
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{Column, StoragePredicate, TypedValue};

impl BasisStore {
    /// The `trained_chunk_count` of the persisted basis for a provider key, or
    /// `None` when the key has no row in `corpus_provider_basis_meta`. Reads
    /// that one metadata row and never `corpus_provider_basis`, so the cost is
    /// independent of the basis size.
    ///
    /// Use this wherever only the count or the presence of a basis is needed
    /// (drain status, growth gates, bootstrap checks); `load` is for callers
    /// that need the blob itself.
    pub fn trained_chunk_count(
        &self,
        model_id: &str,
        model_version: &str,
    ) -> CorpusKitResult<Option<usize>> {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("corpus_provider_basis_meta", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("corpus_provider_basis_meta", "model_version"),
                TypedValue::Text(model_version.to_string()),
            ),
        ]);
        let rows = self
            .storage
            .row_store()
            .query_projected(
                "corpus_provider_basis_meta",
                &["trained_chunk_count"],
                Some(&predicate),
                &[],
                Some(1),
                None,
            )
            .map_err(|e| store_unavailable("basis trained chunk count", e))?;
        match rows.first().and_then(|row| row.get("trained_chunk_count")) {
            Some(TypedValue::Int(count)) => Ok(Some(*count as usize)),
            _ => Ok(None),
        }
    }
}
