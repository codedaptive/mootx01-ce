// ingest_failure_active.rs: `Corpus::ingest_failure_active`, whether the test ingest-failure hook
// is armed, with its production twin.

use super::*;

impl Corpus {
    /// Whether the test ingest-failure hook is armed (always `false` in
    /// production builds — the field does not exist there).
    #[cfg(any(test, feature = "test-seams"))]
    pub(super) fn ingest_failure_active(&self) -> bool {
        self.ingest_failure_hook
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
    }

    #[cfg(not(any(test, feature = "test-seams")))]
    pub(super) fn ingest_failure_active(&self) -> bool {
        false
    }
}
