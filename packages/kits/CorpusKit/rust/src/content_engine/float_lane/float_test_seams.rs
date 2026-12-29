// float_test_seams.rs: the forced-error test seams of the float lane.

use super::*;

impl CorpusContentEngine {
    /// Test seam: force the next per-signal float call to report a store
    /// error for the DEFAULT slot (single-use).
    pub fn test_force_float_store_error(&self, message: impl Into<String>) {
        if let Ok(mut guard) = self.forced_float_error.lock() {
            *guard = Some(message.into());
        }
    }

    /// Test seam: force the next default float call to report provider opt-out.
    #[cfg(feature = "canonical-test-seams")]
    pub fn test_force_float_provider_opt_out(&self) {
        self.forced_float_provider_opt_out
            .store(true, Ordering::Release);
    }
}
