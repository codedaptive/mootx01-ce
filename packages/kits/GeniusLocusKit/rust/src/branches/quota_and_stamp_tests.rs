// codechi:test rit
// quota_and_stamp_tests.rs — the active-branch quota, row release on promote,
// and the caller instants branch captures and derive snapshots file at.

use std::collections::BTreeSet;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::test_support::{branch_capture, coord_with_parent, NOW};
use super::{BranchError, BranchStatus, MAX_ACTIVE_BRANCHES};

// DoS: the active-branch quota refuses derivation past MAX_ACTIVE_BRANCHES,
// and terminal (discarded) branches free a slot, since they do not count.
#[test]
// slow: the active-branch quota requires MAX_ACTIVE_BRANCHES snapshots before testing refusal and slot reuse.
fn active_branch_quota_bounds_live_branches_and_terminal_frees_a_slot() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let mut ids = Vec::new();
    for i in 0..MAX_ACTIVE_BRANCHES {
        ids.push(coord.glk_derive_branch(format!("b{i}"), &h, NOW).unwrap());
    }
    // One more active branch must be refused.
    match coord.glk_derive_branch("over", &h, NOW) {
        Err(BranchError::ActiveBranchQuotaExceeded { active, maximum }) => {
            assert_eq!(active, MAX_ACTIVE_BRANCHES);
            assert_eq!(maximum, MAX_ACTIVE_BRANCHES);
        }
        other => panic!("expected ActiveBranchQuotaExceeded, got {other:?}"),
    }
    // Discarding a branch frees a slot (terminal branches don't count),
    // and the freed branch's rows were released.
    coord.glk_discard_branch(ids[0], NOW).unwrap();
    assert_eq!(coord.branch_handle_for(ids[0]).unwrap().recall(NOW).len(), 0);
    // Now one more derive succeeds.
    assert!(coord.glk_derive_branch("after-free", &h, NOW).is_ok());
}

// DoS: promotion releases the branch's row copy (rows live in the parent
// now); the Won status shell remains resolvable.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn promote_releases_branch_rows_keeping_status_shell() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("b", &h, NOW).unwrap();
    branch_capture(&coord, bid, "beta");
    let _ = coord.glk_promote_branch(bid, &h, NOW).unwrap();
    assert_eq!(coord.branch_handle_for(bid).unwrap().status(), BranchStatus::Won);
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().recall(NOW).len(),
        0,
        "promoted branch rows are released; only the status shell remains"
    );
}

/// The caller's derive/capture instant (2024-03-05T06:07:08.123Z), later
/// than every parent capture at `NOW`.
const CALLER_NOW: i64 = 1_709_618_828_123;
/// An authored-in-the-world instant (2022-07-01T00:00:00Z).
const AUTHORED_AT: i64 = 1_656_633_600_000;

// A branch capture files at the caller's `now`, returned and persisted;
// an explicit event time is kept.
#[test]
fn branch_capture_stamps_caller_instant() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("stamp", &h, NOW).unwrap();
    let mut frame = CaptureFrame::new(
        "gamma",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "bob",
        "test-v1",
    );
    frame.event_time = Some(AUTHORED_AT);
    let branch = coord.branch_handle_for(bid).unwrap();
    let drawer = branch.capture(frame, CALLER_NOW).unwrap();
    assert_eq!(drawer.filed_at, CALLER_NOW, "returned filed_at must be the caller's now");
    assert_eq!(drawer.event_time, AUTHORED_AT, "returned event_time must keep the frame's value");
    let stored = branch.branch_estate().get_drawer(&drawer.id).unwrap().expect("persisted");
    assert_eq!(stored.filed_at, CALLER_NOW, "persisted filed_at must be the caller's now");
    assert_eq!(stored.event_time, AUTHORED_AT, "persisted event_time must keep the frame's value");
}

// Both derive paths file their snapshot copies at the derive `now` and
// keep each source row's event time.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn derive_branch_snapshot_stamps_caller_instant() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let mut dated = CaptureFrame::new(
        "beta",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    dated.event_time = Some(AUTHORED_AT);
    coord.capture(&h, dated, NOW).unwrap();
    let expected_events: BTreeSet<i64> = [NOW, AUTHORED_AT].into_iter().collect();

    let bid = coord.glk_derive_branch("snap", &h, CALLER_NOW).unwrap();
    let copies = coord.branch_handle_for(bid).unwrap().recall(CALLER_NOW);
    assert_eq!(copies.len(), 2);
    assert!(
        copies.iter().all(|row| row.filed_at == CALLER_NOW),
        "glk_derive_branch copies must file at the derive now: {:?}",
        copies.iter().map(|row| row.filed_at).collect::<Vec<_>>()
    );
    assert_eq!(
        copies.iter().map(|row| row.event_time).collect::<BTreeSet<_>>(),
        expected_events,
        "glk_derive_branch copies must keep the source event times"
    );

    let child_now = CALLER_NOW + 1_000;
    let child = coord.glk_derive_branch_from_branch("snap-child", bid, child_now).unwrap();
    let child_copies = coord.branch_handle_for(child).unwrap().recall(child_now);
    assert_eq!(child_copies.len(), 2);
    assert!(
        child_copies.iter().all(|row| row.filed_at == child_now),
        "glk_derive_branch_from_branch copies must file at the derive now: {:?}",
        child_copies.iter().map(|row| row.filed_at).collect::<Vec<_>>()
    );
    assert_eq!(
        child_copies.iter().map(|row| row.event_time).collect::<BTreeSet<_>>(),
        expected_events,
        "glk_derive_branch_from_branch copies must keep the source event times"
    );
}

// Discard stamps the caller's `now` as the created-at of both sentinel
// estates the released branch holds (Swift twin: discardStampsCallerInstant).
#[test]
fn discard_stamps_caller_instant() {
    // 2027-05-11T01:46:40Z: later than both the parent's NOW and the derive instant.
    const DISCARD_NOW: i64 = 1_810_000_000_000;
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("discard-clock", &h, CALLER_NOW).unwrap();

    coord.glk_discard_branch(bid, DISCARD_NOW).unwrap();

    let branch = coord.branch_handle_for(bid).unwrap();
    assert_eq!(branch.branch_estate.manifest().unwrap().created_at, DISCARD_NOW);
    assert_eq!(branch.parent_estate.manifest().unwrap().created_at, DISCARD_NOW);
}
