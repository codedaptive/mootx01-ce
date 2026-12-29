// reindex_pass_tries.rs: the test seam counting the young-basis settle's
// attempts to take the one-pass-at-a-time reindex gate, so a test sees a
// settle reach the gate whatever lock the attempt uses, without timing it.
//
// Tests: rust/tests/integration/reindex_pass_gate_tests.rs.

use super::CorpusContentEngine;

impl CorpusContentEngine {
    /// Test seam: how many times a settle has gone to take the gate (counted in
    /// `settle_young_basis_if_grown` just before its attempt).
    #[cfg(feature = "test-seams")]
    pub fn reindex_pass_tries(&self) -> usize {
        self.reindex_pass_tries.load(std::sync::atomic::Ordering::Acquire)
    }
}
