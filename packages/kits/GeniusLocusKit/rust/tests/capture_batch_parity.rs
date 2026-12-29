// capture_batch_parity.rs — Rust parity tests for `capture_batch`.
//
// Verifies:
//   - Empty frames slice is a no-op returning an empty Vec
//   - A batch of N frames inserts all N drawers and returns them in order
//   - Each returned drawer has a distinct non-empty ID
//   - Unknown handle returns EstateNotOpen
//
// These tests mirror Swift `CaptureBatchTests` in GeniusLocusKit
// `Tests/GeniusLocusKitTests/CaptureBatchTests.swift`.
//
// Transaction semantics: the in-memory backend uses the no-op RowStore
// default for begin/commit/rollback (correct for InMemoryStorage), so
// the batch-insert behaviour is observable via the returned Drawers and
// a follow-up recall. The rollback-on-error path is exercised by the
// SQLite-backed TransactionBoundaryTests (PersistenceKit) rather than
// here — the GLK tests focus on the coordinator's routing and the
// parity contract.
//
// The pieces live in capture_batch_parity/; their shared setup is
// capture_batch_parity/support.rs.

mod batch_insert;
mod caller_instant;
mod classification;
mod quiesce_gate;
mod refusal;
mod support;
mod write_path;
