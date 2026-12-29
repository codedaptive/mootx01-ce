// with_drain_clock.rs: `Corpus::with_drain_clock`, which supplies the
// corpus's ingest-drain clock (S-521).
//
// No test file of its own: the setter's only observable effect is the instant
// a drain hands to the on-encoded callback, which takes a constructed corpus,
// its stores and a queue drain. Covered by
// `corpus_on_encoded_carries_the_injected_drain_clock_instant` in
// rust/tests/integration/corpus_on_encoded_drain_clock_tests.rs.

use super::{Corpus, DrainClock};

impl Corpus {
    /// Supply the drain clock. The ingest drain reads it once per pass, after
    /// the batch ingest, and passes that instant to `on_encoded`. Constructors
    /// default to the system clock.
    pub fn with_drain_clock(mut self, clock: DrainClock) -> Self {
        self.drain_clock = clock;
        self
    }
}
