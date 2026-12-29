//! `ScopedLsaIndex`: the store handles, the wing's model id and serving
//! generation, and whether the wing needs a rebuild. The reclaim, the build
//! and the query are in `scoped_lsa_index/`.

use crate::lsa::LsaProvider;
use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit::provider_coverage_store::CorpusProviderCoverageStore;
use corpus_kit::{ProviderScopeKind, ScopedModelID};
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use synapsekit::VectorStore;

use super::ScopedLsaDocument;

mod build_wing_lsa;
mod query_wing_lsa;
mod reclaim_estate_lsa;

pub struct ScopedLsaIndex {
    storage: Arc<dyn Storage>,
    vectors: Arc<VectorStore>,
    basis: BasisStore,
    counts: CorpusProviderCountsStore,
    coverage: CorpusProviderCoverageStore,
}

impl ScopedLsaIndex {
    pub fn new(storage: Arc<dyn Storage>, vectors: Arc<VectorStore>) -> Self {
        Self {
            basis: BasisStore::new(storage.clone()),
            counts: CorpusProviderCountsStore::new(storage.clone()),
            coverage: CorpusProviderCoverageStore::new(storage.clone()),
            storage, vectors,
        }
    }

    pub fn model_id(wing_id: &str) -> Result<String, String> {
        let raw = format!("lsa-v1/{}", wing_id.to_lowercase());
        ScopedModelID::parse(&raw, ProviderScopeKind::Wing)
            .map(|_| raw)
    }

    fn basis_key(model_id: &str, generation: i64) -> String {
        format!("{model_id}@{generation}")
    }

    fn serving_generation(&self, model_id: &str) -> Result<i64, String> {
        let rows = self.storage.row_store().query(
            "vector_generations",
            Some(&StoragePredicate::Eq(
                Column::new("vector_generations", "model_id"),
                TypedValue::Text(model_id.to_string()),
            )),
            &[], Some(1), None,
        ).map_err(|e| e.to_string())?;
        match rows.first().and_then(|row| row.get("serving_generation")) {
            Some(TypedValue::Int(value)) => Ok(*value),
            _ => Ok(0),
        }
    }

    /// Revalidation runs before training, after factorization, and after all
    /// shadow writes. A false result never flips the serving registry.
    pub fn needs_rebuild(&self, wing_id: &str, cohort: &[ScopedLsaDocument], threshold: f64) -> Result<bool, String> {
        let model = Self::model_id(wing_id)?;
        let epoch = self.serving_generation(&model)?;
        if epoch <= 0 { return Ok(!cohort.is_empty()); }
        let key = Self::basis_key(&model, epoch);
        let Some(baseline) = self.counts.load(&key, "1.1.0").map_err(|e| e.to_string())? else { return Ok(!cohort.is_empty()); };
        let Some(basis) = self.basis.load(&key, "1.1.0").map_err(|e| e.to_string())? else { return Ok(!cohort.is_empty()); };
        let restored = LsaProvider::from_serialized_basis(&basis.basis).map_err(|e| e.to_string())?;
        if restored.basis_vocabulary_size() < baseline.vocab_size { return Ok(true); }
        let references = self.counts.references(&key, "1.1.0").map_err(|e| e.to_string())?;
        let live: HashMap<_, _> = cohort.iter().map(|r| (&r.id, r)).collect();
        if references.iter().any(|r| live.get(&r.content_id).map_or(true, |d| d.revision != r.revision || d.digest != r.digest)) { return Ok(true); }
        let vocabulary = cohort.iter().flat_map(|d| corpus_kit::tokenizer::default_keyword_tokens(&d.text)).collect::<HashSet<_>>().len();
        Ok(if baseline.vocab_size == 0 { vocabulary > 0 } else {
            vocabulary as f64 - baseline.vocab_size as f64 >= baseline.vocab_size as f64 * threshold
        })
    }
}
