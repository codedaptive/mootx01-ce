//! `EstateCoordinator::apply_provisioned_embedding_provider_with_seed`.

use super::*;

impl EstateCoordinator {
    pub(super) fn apply_provisioned_embedding_provider_with_seed(
        &mut self,
        handle: &EstateHandle,
        seed_if_absent: bool,
    ) {
        // Fail-quiet: estate lookup errors here are non-fatal — the Corpus
        // construction that follows will also fail on a stale handle.
        let Ok(estate) = self.estate_for(handle) else { return };
        // Absent key (None) and empty string both mean "no provider
        // provisioned" — emit nothing, just use the configured ensemble.
        let Ok(Some(model_id)) = estate.meta(Self::EMBEDDING_PROVIDER_META_KEY) else {
            return;
        };
        if model_id.is_empty() {
            return;
        }
        if model_id == Self::ENCODER_PROVIDER_ID {
            self.activate_span_encoder(handle, seed_if_absent);
            // The cross encoder loads at the same open, right after the span
            // encoder: a missing model turns
            // the rerank lane off and is reported now, not at the first
            // rerank.
            self.activate_cross_encoder(handle);
            return;
        }
        eprintln!(
            "mootx01 embed-prov: estate {} provisioned embedding_provider '{}' — \
             Rust port records provenance but selects nothing for this id (the Swift \
             port selects apple-nl-v1 and neural-embed-v1 only on Apple platforms)",
            uuid_to_str(&handle.estate_uuid),
            model_id
        );
    }
}
