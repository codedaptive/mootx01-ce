// provider_handle.rs: `ProviderHandle`, the corpus's embedding provider with its trainability.

use super::*;

/// The corpus's embedding provider, retaining its trainability capability.
///
/// ## Why this enum exists
///
/// A `Box<dyn EmbeddingProvider>` upcast from a `Box<dyn TrainableEmbeddingBasis>`
/// cannot recover the `train_on_corpus` / `serialize_basis` methods, so the
/// trainable capability is lost. `reindex` and first-ingest auto-train must
/// retrain the live provider, so the corpus retains the trainable box rather
/// than upcasting it. `Trainable` keeps that box; `Plain` holds a non-trainable
/// provider. `provider()` upcasts a reference to `&dyn EmbeddingProvider` for the
/// embed surface.
pub(crate) enum ProviderHandle {
    /// A trainable distributional provider (RI/LSA). Retains the
    /// `TrainableEmbeddingBasis` capability so the corpus can retrain it.
    Trainable(Box<dyn TrainableEmbeddingBasis>),
    Plain(Box<dyn EmbeddingProvider>),
}
