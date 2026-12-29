// expunge_integrity_sweep.rs
//
// Tests for GLK's `run_expunge_integrity_sweep` maintenance function.
//
// The sweep detects tombstoned rows that have no sealed "tombstone" or
// "expungeOrphan" audit event — the crash-window scenario where step 1
// (LocusKit storage expunge: tombstone+scrub) ran but the process crashed
// before step 3 (the §B-2a audit seal) completed. The sweep re-attempts
// the cross-kit vector+corpus delete and seals a synthetic "expungeOrphan"
// audit to close the audit gap.
//
// Tests:
//   S1 — crash-window: tombstoned row with no audit is detected, re-deleted
//        from corpus, and sealed as expungeOrphan. remediated_count == 1.
//   S2 — no-op: when all tombstoned rows have audits, the sweep is a clean
//        no-op (zero counts, zero errors).
//   S3 — locusOnly crash-window: tombstoned row with no audit, no Corpus or
//        VectorStore registered. Re-delete is a no-op (nothing to delete);
//        the row is sealed as expungeOrphan with remediated_count == 1
//        (the audit gap is closed, even though no vector was ever written).
//   S4 — sweep re-delete removes orphaned distillation-features-v1 lane
//        entry: crash-window after distillation leaves a structural
//        fingerprint entry in the VectorStore; sweep re-delete must scrub
//        the distillation lane as well as the corpus-model lane.
//        Parity with Swift S4: sweepRemediatesOrphanedDistillationLaneEntry.
//   K379 clock gates — the expunge and the sweep stamp the caller's `now`
//        into the removed corpus index-state row's `updated_at_millis`.
//        Parity with Swift: k379ClockGateExpungeStampsCallerNowOnIndexState,
//        k379ClockGateSweepStampsCallerNowOnIndexState.

mod corpus_crash_window;
mod distillation_lane;
mod k379_clock_gates;
mod locus_only;
mod support;
