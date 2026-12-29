// prepared_provider_training.rs: `PreparedProviderTraining`, one provider's computed training state before publication.

use super::ProviderTrainingJob;
use crate::basis_store::PersistedBasis;
use crate::corpus_provider_counts_store::{PersistedCounts, PersistedCountsReference};
use crate::trainable_embedding_basis::TrainableEmbeddingBasis;

/// Fully computed provider state that has not yet touched durable storage.
/// Worker threads return these; the caller publishes them in slot order.
pub(in crate::content_engine) struct PreparedProviderTraining {
    pub(in crate::content_engine) job: ProviderTrainingJob,
    pub(in crate::content_engine) provider: Box<dyn TrainableEmbeddingBasis>,
    pub(in crate::content_engine) counts_accumulator: Box<dyn TrainableEmbeddingBasis>,
    pub(in crate::content_engine) basis_row: PersistedBasis,
    pub(in crate::content_engine) counts_row: PersistedCounts,
    pub(in crate::content_engine) basis_digest: String,
    pub(in crate::content_engine) subsumed_references: Vec<PersistedCountsReference>,
    /// IDs for which `source.record()` returned `None` during training.
    /// The publication loop upserts a non-subsumed sentinel for each because
    /// unresolved content is outside the trained base. It retains the indexed
    /// revision/digest when present, else 0/"" when no checkpoint exists (S-448).
    pub(in crate::content_engine) skipped_references: Vec<PersistedCountsReference>,
}
