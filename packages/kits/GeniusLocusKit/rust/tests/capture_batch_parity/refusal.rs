// codechi:test rit
use genius_locus_kit::{VerbDispatchError, VerbError};
use locus_kit::adjectives::State;

use super::support::{
    audit_snapshot, drawer_bitmap_snapshot, pending_predecessor, refused_batch, refused_batch_frame, NOW,
};

/// A batch whose successor names a pending predecessor's lineage is refused with the
/// typed `VerbError::DisciplineViolation`: verb `captureBatch`, the gate's endpoints
/// (pending 1 to superseded 16), and the gate's text. The refusal must reach the caller
/// as that variant, not flattened into `UnderlyingEstateFailure`.
#[test]
fn capture_batch_refusal_surfaces_typed_discipline_violation() {
    let (mut coord, handle, _storage, old) = pending_predecessor();
    let err = coord
        .capture_batch(&handle, refused_batch(&old), NOW + 1)
        .expect_err("a pending predecessor must refuse the batch");
    match err {
        VerbDispatchError::Verb(VerbError::DisciplineViolation { verb, from, to, reason }) => {
            assert_eq!(verb, "captureBatch");
            assert_eq!(from, State::Pending.raw_value());
            assert_eq!(to, State::Superseded.raw_value());
            assert!(
                reason.contains("illegal state transition: pending --supersede-->"),
                "gate text missing from reason: {reason}"
            );
        }
        other => panic!("expected VerbError::DisciplineViolation, got {other:?}"),
    }
}

/// Control for the fixture: single `capture` of a successor to the same pending
/// predecessor returns the typed case through the verb's remap. A passing control
/// with a failing batch test isolates the batch path rather than the fixture.
#[test]
fn single_capture_refusal_surfaces_typed_discipline_violation() {
    let (coord, handle, _storage, old) = pending_predecessor();
    let err = coord
        .capture(
            &handle,
            refused_batch_frame("pending successor", Some(old.lineage_id)),
            NOW + 1,
        )
        .expect_err("a pending predecessor must refuse capture");
    match err {
        VerbDispatchError::Verb(VerbError::DisciplineViolation { verb, from, to, reason }) => {
            assert_eq!(verb, "capture");
            assert_eq!(from, State::Pending.raw_value());
            assert_eq!(to, State::Superseded.raw_value());
            assert!(
                reason.contains("illegal state transition: pending --supersede-->"),
                "gate text missing from reason: {reason}"
            );
        }
        other => panic!("expected VerbError::DisciplineViolation, got {other:?}"),
    }
}

/// The same refused batch leaves the drawer rows (ids and bitmaps) and the audit trail as
/// they were before the call. The batch is one source transaction, so the earlier item it
/// had already written rolls back with it. Wing and room nodes are not compared: every
/// frame reuses the predecessor's wing and room, so the batch creates none.
#[test]
fn capture_batch_refusal_writes_nothing() {
    let (mut coord, handle, _storage, old) = pending_predecessor();
    let drawers_before = drawer_bitmap_snapshot(&coord, &handle);
    let audit_before = audit_snapshot(&coord, &handle);
    coord
        .capture_batch(&handle, refused_batch(&old), NOW + 1)
        .expect_err("a pending predecessor must refuse the batch");
    assert_eq!(
        drawer_bitmap_snapshot(&coord, &handle),
        drawers_before,
        "a refused batch must leave the drawer rows unchanged"
    );
    assert_eq!(
        audit_snapshot(&coord, &handle),
        audit_before,
        "a refused batch must leave the audit trail unchanged"
    );
}
