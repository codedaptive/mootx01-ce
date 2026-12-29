// train_trainable_slots.rs: `CorpusContentEngine::train_trainable_slots`, the
// public training entry, which takes the reindex pass gate and runs the
// training pass (`train_trainable_slots_impl`, in content_engine/train_trainable_slots_impl.rs).

use super::*;

impl CorpusContentEngine {
    /// Stream-train every trainable slot that lacks a CURRENT basis or restorable
    /// counts (or every trainable slot when `force`), with bounded provider-level
    /// parallel compute and deterministic configured-slot publication. Waits while
    /// a reindex or young-basis settle pass runs, so it never trains inside a pass.
    ///
    /// A non-forced call skips a slot only when it holds an established basis
    /// (digest set and basis row present) and its counts restore would not
    /// miss. An untrained slot or an absent basis row trains as
    /// `Corpus(FirstTrain)`; an established slot whose counts row is absent,
    /// holds the invalidation sentinel, or carries a stale codec frame retrains
    /// as `Corpus(NoCountsRow)`, forced or not.
    ///
    /// Crash safety per provider: accumulation/finalization are in-memory
    /// only — a crash loses nothing durable; the resumed run retrains that
    /// provider from zero. The commit is ONE atomic transaction writing
    /// the basis AND its training-corpus counts (the metadata pair that
    /// must agree). Providers already committed are skipped on a non-forced
    /// resume (their persisted digest is current and their counts restore).
    ///
    /// Bounded: texts stream in pages of `TRAINING_PAGE_SIZE`;
    /// per-provider accumulator state is vocabulary-scale.
    ///
    /// Returns model_id → basis digest for every trainable slot.
    pub fn train_trainable_slots(
        &self,
        now_millis: i64,
        force: bool,
    ) -> CorpusKitResult<std::collections::BTreeMap<String, String>> {
        let _pass = self.lock_reindex_pass();
        self.train_trainable_slots_impl(now_millis, force, None, None, None, None)
    }
}
