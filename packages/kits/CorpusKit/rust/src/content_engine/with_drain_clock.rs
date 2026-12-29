// with_drain_clock.rs: `CorpusContentEngine::with_drain_clock`, which supplies
// the engine's drain clock (S-521).
//
// No test file of its own: the setter's only observable effect is the instant
// a drain hands to the on-encoded callback, which takes a constructed engine,
// its stores and a queue drain. Covered by
// `on_encoded_carries_the_injected_drain_clock_instant` in
// rust/tests/integration/drain_clock_on_encoded_tests.rs.

use super::{CorpusContentEngine, DrainClock};

impl CorpusContentEngine {
    /// Supply the drain clock. The engine reads it once per drain unit, after
    /// the unit's batch commits, and passes that instant to `on_encoded`.
    /// Constructors default to the system clock.
    pub fn with_drain_clock(mut self, clock: DrainClock) -> Self {
        self.drain_clock = clock;
        self
    }
}
