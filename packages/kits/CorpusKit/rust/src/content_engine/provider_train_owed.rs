// provider_train_owed.rs: `CorpusContentEngine::provider_train_owed`, whether
// a provider-train job is owed, read from the engine's queue.
//
// Tests: rust/tests/integration/provider_train_owed_tests.rs.

use super::*;
use crate::provider_train_duty::CorpusProviderTrainDuty;

impl CorpusContentEngine {
    /// Whether provider training is owed: true while a job on the
    /// `corpus-provider-train` stream, for any configuration fingerprint, is
    /// pending or claimed on the engine's queue. It claims nothing and trains
    /// nothing, and it reads the queue only, never the provider attestation.
    /// A queue that cannot be opened or read is an error, never `Ok(false)`.
    pub fn provider_train_owed(&self) -> CorpusKitResult<bool> {
        CorpusProviderTrainDuty::mount(&self.storage)?.has_live_marker()
    }
}
