// provider_fixtures.rs: real providers counted or trained on the corpus, and their persisted counts and basis.

use crate::basis_store::{BasisStore, PersistedBasis};
use crate::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};
use crate::TrainableEmbeddingBasis;
use persistence_kit::Storage;
use std::sync::Arc;
use synapsekit::EmbeddingProvider;
use super::real_provider::RealProvider;
use super::test_constants::{DOCUMENT_COUNT, MODEL_VERSION, NOW_MILLIS};

fn corpus_texts() -> Vec<String> {
    (0..DOCUMENT_COUNT)
        .map(|i| format!("record {i} alpha beta topic{} gamma", i % 4))
        .collect()
}

/// A provider with its maintained counts folded from the corpus.
pub(super) fn counted(mut provider: RealProvider) -> RealProvider {
    for text in corpus_texts() {
        provider.add_to_counts(&text);
    }
    provider
}

/// A provider trained and finalized on the corpus, for a basis.
pub(super) fn basis_trained(mut provider: RealProvider) -> RealProvider {
    let texts = corpus_texts();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    provider.train_on_corpus(&refs);
    provider
}

pub(super) fn persist(storage: &Arc<dyn Storage>, provider: &RealProvider) {
    CorpusProviderCountsStore::new(Arc::clone(storage))
        .persist_counts_into(
            provider,
            provider.model_id(),
            MODEL_VERSION,
            provider.doc_count(),
            provider.counts_vocabulary_size(),
            NOW_MILLIS,
            &storage.row_store(),
            true,
        )
        .expect("persist counts");
}

pub(super) fn persist_basis(storage: &Arc<dyn Storage>, provider: &RealProvider) {
    BasisStore::new(Arc::clone(storage))
        .upsert(&PersistedBasis {
            model_id: provider.model_id().to_string(),
            model_version: MODEL_VERSION.to_string(),
            basis: provider.serialize_basis(),
            trained_at_secs: NOW_MILLIS / 1000,
            trained_chunk_count: DOCUMENT_COUNT,
        })
        .expect("persist basis");
}

pub(super) fn overwrite_counts_blob(counts: &CorpusProviderCountsStore, model_id: &str, blob: Vec<u8>) {
    counts
        .upsert(&PersistedCounts {
            model_id: model_id.to_string(),
            model_version: MODEL_VERSION.to_string(),
            counts: blob,
            document_count: DOCUMENT_COUNT,
            vocab_size: 0,
            updated_at_millis: NOW_MILLIS,
        })
        .expect("overwrite counts blob");
}
