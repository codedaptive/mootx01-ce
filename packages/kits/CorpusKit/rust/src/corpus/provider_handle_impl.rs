// provider_handle_impl.rs: `impl ProviderHandle`: the embed surface and the trainable box.

use super::*;

impl ProviderHandle {
    /// Borrow the embed surface. For `Trainable`, upcasts the trainable box to
    /// `&dyn EmbeddingProvider`, a supertrait of `TrainableEmbeddingBasis`.
    pub(crate) fn provider(&self) -> &dyn EmbeddingProvider {
        match self {
            ProviderHandle::Trainable(b) => b.as_ref() as &dyn EmbeddingProvider,
            ProviderHandle::Plain(b) => b.as_ref(),
        }
    }

    /// Borrow the trainable box (to call `serialize_basis` /
    /// `reconstruct_trainable_basis`), or `None` when the provider is not trainable.
    pub(crate) fn as_trainable(&self) -> Option<&dyn TrainableEmbeddingBasis> {
        match self {
            ProviderHandle::Trainable(b) => Some(b.as_ref()),
            ProviderHandle::Plain(_) => None,
        }
    }
}
