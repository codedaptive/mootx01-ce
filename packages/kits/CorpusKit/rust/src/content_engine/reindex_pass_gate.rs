// reindex_pass_gate.rs: the two ways into the engine's one-pass-at-a-time
// gate (`CorpusContentEngine::reindex_pass`): the wait a reindex, train or
// first-ingest entry makes, and the young-basis settle's attempt, which never
// waits; plus the test seam that lets a test see a reindex held at the gate
// before its Find step without timing it. The settle's seam is in
// `content_engine/reindex_pass_tries.rs`. The two lock helpers are `pub(super)`
// parts of the gate, used only by the engine's reindex entries, its direct
// train entry (`train_trainable_slots`, which waits), first ingest outside a
// pass (which waits) and settle; the file's one public symbol is the seam.
//
// Tests: rust/tests/integration/reindex_pass_gate_tests.rs.

use std::sync::{MutexGuard, TryLockError};

use super::CorpusContentEngine;

impl CorpusContentEngine {
    /// Waits for the reindex pass gate and holds it. A poisoned gate is taken
    /// as held: the pass it guards keeps no state of its own in the lock.
    pub(super) fn lock_reindex_pass(&self) -> MutexGuard<'_, ()> {
        #[cfg(feature = "test-seams")]
        self.reindex_pass_waiters.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        let guard = self.reindex_pass.lock().unwrap_or_else(|p| p.into_inner());
        #[cfg(feature = "test-seams")]
        self.reindex_pass_waiters.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        guard
    }

    /// Takes the reindex pass gate if it is free; `None` when a pass holds it.
    /// Never waits. A poisoned gate is taken, as in `lock_reindex_pass`.
    pub(super) fn try_lock_reindex_pass(&self) -> Option<MutexGuard<'_, ()>> {
        match self.reindex_pass.try_lock() {
            Ok(guard) => Some(guard),
            Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(TryLockError::WouldBlock) => None,
        }
    }

    /// Test seam: how many reindex, train or first-ingest calls are inside `lock_reindex_pass` right
    /// now (counted from before the lock until the gate is theirs, so a call
    /// that finds the gate free counts for an instant).
    #[cfg(feature = "test-seams")]
    pub fn reindex_pass_waiters(&self) -> usize {
        self.reindex_pass_waiters.load(std::sync::atomic::Ordering::Acquire)
    }
}
