// publish_busy_refusals.rs: `CorpusContentEngine::publish_busy_refusals`, the
// test-only read of how many busy refusals the reindex publish commit has met.
//
// Tests: rust/tests/integration/basis_publication_busy_tests.rs.

use super::*;

impl CorpusContentEngine {
    /// Test seam: how many busy refusals the reindex publish commit has met
    /// since the engine opened.
    pub fn publish_busy_refusals(&self) -> u64 {
        self.publish_busy_refusals.load(Ordering::Acquire)
    }
}
