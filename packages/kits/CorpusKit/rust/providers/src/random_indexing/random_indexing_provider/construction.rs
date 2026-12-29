use std::collections::HashMap;

use crate::random_indexing::{RI_DIMENSION, RI_PROJECTION_SEED};
use crate::term_document_counts::TermDocumentCounts;

use super::RandomIndexingProvider;

impl RandomIndexingProvider {
    /// Construct a separately trained RI basis with its canonical identity.
    pub fn with_representation(representation: synapsekit::RIRepresentation) -> Self {
        Self::with_parameters(representation.model_id(), representation.model_version(), RI_PROJECTION_SEED)
    }

    /// The identity fixes the trained vector space. Custom identities keep the
    /// 2048-dimensional space.
    pub fn dimensions(&self) -> usize {
        synapsekit::RIRepresentation::for_model_id(&self.model_id)
            .map(|profile| profile.dimensions()).unwrap_or(RI_DIMENSION)
    }

    /// Build an untrained provider with the canonical defaults:
    /// `model_id = "random-indexing-v1"`, `model_version = "1.1.0"`,
    /// projection seed = `RI_PROJECTION_SEED`.
    pub fn new() -> Self {
        Self::with_parameters("random-indexing-v1", "1.1.0", RI_PROJECTION_SEED)
    }

    /// Build with explicit identity and projection seed.
    ///
    /// The seed is parameterized for test isolation; production callers
    /// use [`RandomIndexingProvider::new`] so the seed stays the cross-port
    /// constant and all stored vectors key consistently.
    pub fn with_parameters(
        model_id: impl Into<String>,
        model_version: impl Into<String>,
        projection_seed: u64,
    ) -> Self {
        RandomIndexingProvider {
            model_id: model_id.into(),
            model_version: model_version.into(),
            projection_seed,
            vocab: HashMap::new(),
            counts: TermDocumentCounts::new(),
            idf_table: HashMap::new(),
            mean_direction: Vec::new(),
            is_finalized: false,
        }
    }
}

impl Default for RandomIndexingProvider {
    fn default() -> Self {
        Self::new()
    }
}
