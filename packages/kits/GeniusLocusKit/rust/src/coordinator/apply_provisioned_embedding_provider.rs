//! `EstateCoordinator::apply_provisioned_embedding_provider`: Read the provisioned
//! `embedding_provider` manifest key and act on it.

use super::*;

impl EstateCoordinator {
    /// Read the provisioned `embedding_provider` manifest key and act on it.
    ///
    /// `"encoder"` → `activate_span_encoder`: build the span encoder from the
    /// active registry row and register it for the recall rerank stage and
    /// the `spanEncode` duty (both ports; the Corpus ensemble is untouched).
    /// This call is the open-path activation and seeds the bundled
    /// encoder_models row when the registry has no active row; a registry
    /// that still has none (the seed failed) leaves the encoder lane off.
    ///
    /// Any other non-empty value → one provenance line on stderr and no
    /// selection. The Swift port selects `apple-nl-v1` and `neural-embed-v1`
    /// only on Apple platforms built with the `AppleEncoders` trait; the Rust
    /// port selects only `encoder`. The parity ruling
    /// (GENIUSLOCUSKIT_SPEC § ExternalCorpus hybrid recall (Embedding-provider
    /// selection)) keeps the key readable on both ports so log correlation works
    /// and a silently-ignored selection can never mislabel a benchmark arm.
    pub fn apply_provisioned_embedding_provider(&mut self, handle: &EstateHandle) {
        self.apply_provisioned_embedding_provider_with_seed(handle, true);
    }
}
