// codechi:test zit
use genius_locus_kit::VerbDispatchError;

use super::support::{frame, open_one, NOW};

// -----------------------------------------------------------------------
// B1 Finding #1 regression — quiesce gate for capture_batch
// -----------------------------------------------------------------------

/// A quiesced estate must reject `capture_batch` with `EstateQuiesced` BEFORE
/// any write transaction is opened, so a quiesced estate never holds the WAL
/// write lock (planned security hardening — B1 finding #1). This is the
/// Rust-port parity mirror of
/// `QuiescedVerbGateTests.quiescedEstateRejectsCaptureBatch` in the Swift suite.
#[test]
fn capture_batch_quiesced_estate_returns_estate_quiesced() {
    let (mut coord, handle) = open_one();
    coord.quiesce(&handle).expect("quiesce must succeed");

    let err = coord
        .capture_batch(&handle, vec![frame("should be rejected")], NOW)
        .expect_err("quiesced estate must reject capture_batch");

    assert!(
        matches!(err, VerbDispatchError::EstateQuiesced { .. }),
        "expected EstateQuiesced, got {err:?}"
    );
}

/// A mounted estate must accept `capture_batch` — the quiesce gate must not be
/// a spurious barrier on the happy path. Mirrors Swift
/// `QuiescedVerbGateTests.mountedEstateAcceptsCaptureBatch`.
#[test]
fn capture_batch_mounted_estate_succeeds() {
    let (mut coord, handle) = open_one();
    let result = coord
        .capture_batch(&handle, vec![frame("gate is not a spurious barrier")], NOW)
        .expect("mounted estate must accept capture_batch");
    assert_eq!(result.len(), 1, "one frame must produce one drawer");
}
