use super::*;

impl CorpusContentEngine {
    /// The provider-train duty's work: claim, train and cover the configured providers, then
    /// attest their generation.
    pub(crate) fn train_and_attest_providers(&self, now_millis: i64) -> CorpusKitResult<()> {
        self.register_claims(now_millis)?;
        // Passage coverage is published by reindex, not whole-record backfill.
        #[cfg(feature = "standalone-passages")]
        if matches!(self.configuration.index_unit(), CorpusIndexUnitPolicy::TokenWindows { .. }) {
            return self.reindex(now_millis);
        }
        // Keep the serving generation stable through the last coverage commit and attestation.
        let _pass = self.lock_reindex_pass();
        self.train_trainable_slots_impl(now_millis, false, None, None, None, None)?;
        self.backfill_provider_coverage(now_millis, 500)?; // Swift's default coverage batch size.
        self.provider_configuration_store.mark_current(&self.provider_generation_token(), now_millis)
    }
}
