// expunge_vector_orphan.rs
//
// Parity tests for GLK's cross-kit vector delete on expunge.
// Rust mirror of Swift's ExpungeVectorOrphanTests.swift.
//
// The gap this closes: before GLK orchestration landed, Rust `expunge` called
// only `estate.expunge` — the Corpus and standalone SynapseKit were never
// cleaned up. A user's "deleted" memory could still be recalled through the
// BM25/vector semantic lanes.
//
// Tests (in expunge_vector_orphan/):
//   E1 — corpus no longer recalls the expunged drawer after expunge.
//   E2 — corpus.remove was invoked: chunk count for the source_id drops to zero.
//   E3 — standalone VectorStore without Corpus triggers CrossKitVectorDeleteFailed.
//   E4 — locusOnly estate expunge (no corpus, no vector store) succeeds without
//        attempting a cross-kit delete.
//   E5 — happy path: success audit sealed AFTER cross-kit delete (§B-2a ordering).
//   E6 — step-2 fails: orphan audit present, NO success audit, throw fires.
//   E7 — validation failure: no mutation, no audit (validation-first preserved).
//   E8 — double-failure: step-2 fails AND orphan-seal fails; returned error carries
//        both failure reasons; the coordinator does NOT swallow the seal error.
//   E9 — a drawer with no lane entry expunges as a no-op for the lane
//        (parity with Swift E9: expungeOfUnfingerprintedDrawerSucceeds).
//   E10 — lineage cascade scrubs every member's lane entry (parity with Swift E10:
//         expungeScrubsLaneEntriesAcrossLineage).
//
// E1-E2 are in corpus_removal.rs, E3-E4 in fail_closed.rs, E5-E6 in
// audit_ordering.rs, E7 in validation_first.rs, E8 in double_failure.rs and
// E9-E10 in lane_scrub.rs; the shared helpers are in support.rs.

mod audit_ordering;
mod corpus_removal;
mod double_failure;
mod fail_closed;
mod lane_scrub;
mod support;
mod validation_first;
