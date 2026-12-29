// load_trained_provider.rs: `Corpus::load_trained_provider`, restores a slot's trained provider from its persisted basis.

use super::*;

impl Corpus {
    /// Reconstruct a trained provider from the persisted basis the caller
    /// resolved for this slot, or return the handle unchanged when there is
    /// none (untrained, or refused for format-version skew) or the handle is
    /// not trainable.
    ///
    /// Reconstruction routes through the `TrainableEmbeddingBasis::reconstruct_basis`
    /// witness on the trainable box — core never names the concrete provider
    /// type, so layering (providers → core) is preserved. The reconstructed
    /// provider is a plain `Box<dyn EmbeddingProvider>` (a trait object cannot
    /// return `Self`), so it is held as `Plain`: it is fully trained and serves
    /// the dense lane, but a subsequent `reindex` rebuilds from a
    /// freshly-constructed trainable provider (the empty factory blob) rather
    /// than mutating this restored one. A corrupt blob errors here; propagate
    /// rather than silently serving an untrained provider.
    pub(super) fn load_trained_provider(
        handle: ProviderHandle,
        persisted: Option<&PersistedBasis>,
    ) -> CorpusKitResult<ProviderHandle> {
        let trainable = match &handle {
            ProviderHandle::Trainable(b) => b,
            ProviderHandle::Plain(_) => return Ok(handle),
        };
        match persisted {
            Some(persisted) => {
                let restored = trainable.reconstruct_basis(&persisted.basis)?;
                Ok(ProviderHandle::Plain(restored))
            }
            None => Ok(handle),
        }
    }
}
