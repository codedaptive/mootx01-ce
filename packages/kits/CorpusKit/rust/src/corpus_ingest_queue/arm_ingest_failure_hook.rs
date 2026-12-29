// arm_ingest_failure_hook.rs: `Corpus::arm_ingest_failure_hook`, the test-only ingest failure seam.

use super::*;

impl Corpus {
    /// Arm (or clear) the test-only ingest failure hook. Never used in
    /// production.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn arm_ingest_failure_hook(&self, hook: Option<IngestFailureHook>) {
        if let Ok(mut guard) = self.ingest_failure_hook.lock() {
            *guard = hook;
        }
    }
}
