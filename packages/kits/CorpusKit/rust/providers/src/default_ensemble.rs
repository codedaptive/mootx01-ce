//! Estate-wide RI remains the default. GLK owns independent wing LSA bases.
use corpus_kit::EmbeddingModelConfig;

use crate::RandomIndexingProvider;

/// The default recall ensemble (untrained): RandomIndexing only.
///
/// `RandomIndexing` is `models[0]`, the signal the Corpus's single-signal
/// entry points delegate to.
///
/// Constructed fresh on each call: `EmbeddingModelConfig` is not `Clone`.
pub fn default_ensemble() -> Vec<EmbeddingModelConfig> {
    vec![
        EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        },
    ]
}

#[cfg(test)]
mod scoped_ownership_tests {
    #[test]
    fn default_estate_ensemble_keeps_ri_and_delegates_lsa_to_wings() {
        let models = super::default_ensemble();
        assert_eq!(models.len(), 1);
        assert!(matches!(&models[0], corpus_kit::EmbeddingModelConfig::RandomIndexing { .. }));
    }
}
