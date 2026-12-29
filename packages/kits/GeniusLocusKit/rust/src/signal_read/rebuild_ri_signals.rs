use super::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use std::sync::Arc;

impl EstateCoordinator {
    pub fn rebuild_ri_signals(&mut self, handle: &EstateHandle, profiles: &[synapsekit::RIRepresentation],
        now_millis: i64, budget: &corpus_kit::RetrainingBudget) -> Result<corpus_kit::CorpusRetrainingReport, SignalReadError> {
        let existing = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, _, source) = existing.scoped_lsa_resources();
        let mut models = corpus_kit_providers::default_ensemble();
        for profile in [synapsekit::RIRepresentation::Int8_2048, synapsekit::RIRepresentation::Int8_512] {
            if profiles.contains(&profile) {
                models.push(corpus_kit::EmbeddingModelConfig::RandomIndexing {
                    provider: Box::new(corpus_kit_providers::RandomIndexingProvider::with_representation(profile)),
                });
            }
        }
        let configuration = corpus_kit::CorpusContentConfiguration::new(
            corpus_kit::CorpusOperatingMode::Attached, corpus_kit::CorpusIndexUnitPolicy::WholeContent)
            .map_err(signal_underlying)?;
        let corpus = Arc::new(
            corpus_kit::CorpusContentEngine::open(storage, configuration, source, models)
                .map_err(signal_underlying)?
                .with_claim_gate(Arc::new(self.foreground_gate())),
        );
        let report = corpus.reindex_with_budget(now_millis, budget)
            .map_err(signal_underlying)?;
        self.register_corpus(handle, corpus)
            .map_err(signal_underlying)?;
        self.mark_container_centroids_dirty(handle, now_millis)?;
        Ok(report)
    }
}
