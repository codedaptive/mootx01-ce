// codechi:test rit
// disqualify_tests.rs — the disqualification marker: setting it, the promote
// and merge refusals, discard clearing it, and the disqualify refusals.
// Over 150 lines: the tests of the disqualification marker; the conversion splits a test file only past 300 lines.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

use crate::coordinator::EstateCoordinator;

use super::test_support::{all_frame, branch_capture, coord_with_parent, NOW};
use super::{BranchError, BranchStatus};

/// Reason every disqualification test marks a branch with. Tests compare
/// against this exact string, so a payload that is trimmed, truncated or
/// replaced fails the assertion.
const DQ_REASON: &str = "silent concept loss: 2 concepts dropped";

// DQ1: disqualify sets the marker and keeps the reason. The marker sits
// beside the lifecycle status, so the branch stays Active.
#[test]
fn dq1_disqualify_sets_marker_and_keeps_reason() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq1", &h, NOW).unwrap();
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();
    let branch = coord.branch_handle_for(bid).unwrap();
    assert!(branch.is_disqualified(), "disqualify must set the marker");
    assert_eq!(branch.disqualification_reason(), Some(DQ_REASON));
    assert_eq!(
        branch.status(),
        BranchStatus::Active,
        "disqualify does not change the lifecycle status"
    );
}

// DQ2: promote refuses a disqualified branch with the marker's reason.
// Nothing reaches the parent, and the branch keeps its marker and status.
#[test]
fn dq2_promote_refuses_disqualified_branch() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq2", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();

    let result = coord.glk_promote_branch(bid, &h, NOW);
    assert!(
        matches!(
            &result,
            Err(BranchError::Disqualified { branch_id, reason })
                if *branch_id == bid && reason.as_str() == DQ_REASON
        ),
        "promote must refuse with Disqualified carrying the reason, got {result:?}"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        1,
        "parent did not gain the branch row"
    );
    let branch = coord.branch_handle_for(bid).unwrap();
    assert_eq!(branch.status(), BranchStatus::Active);
    assert_eq!(branch.disqualification_reason(), Some(DQ_REASON));
}

// DQ3: merge applies the same guard as promote. A cherry-pick from a
// disqualified branch is refused and the parent is unchanged.
#[test]
fn dq3_merge_refuses_disqualified_branch() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq3", &h, NOW).unwrap();
    let row = branch_capture(&coord, bid, "gamma");
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();

    let result = coord.glk_merge_drawers(&[row], bid, &h, NOW);
    assert!(
        matches!(
            &result,
            Err(BranchError::Disqualified { branch_id, reason })
                if *branch_id == bid && reason.as_str() == DQ_REASON
        ),
        "merge must refuse with Disqualified carrying the reason, got {result:?}"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        1,
        "parent unchanged by the refused merge"
    );
}

// DQ4: discard accepts a disqualified branch, releases its rows and clears
// the marker along with the reason. A promote after discard is refused as
// terminal (NotActive), not as disqualified.
#[test]
fn dq4_discard_accepts_disqualified_and_clears_marker() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq4", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();

    coord
        .glk_discard_branch(bid, NOW)
        .expect("discard must accept a disqualified branch");
    let branch = coord.branch_handle_for(bid).unwrap();
    assert_eq!(branch.status(), BranchStatus::Discarded);
    assert!(!branch.is_disqualified(), "discard clears the marker");
    assert_eq!(branch.disqualification_reason(), None);

    let promoted = coord.glk_promote_branch(bid, &h, NOW);
    assert!(
        matches!(
            &promoted,
            Err(BranchError::NotActive { branch_id, status })
                if *branch_id == bid && *status == BranchStatus::Discarded
        ),
        "a discarded branch stays unpromotable as NotActive, got {promoted:?}"
    );
}

// DQ5: a branch that was never disqualified reads as clean and promotes
// exactly as it did before the marker existed.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn dq5_normal_branch_unaffected() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq5", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    let branch = coord.branch_handle_for(bid).unwrap();
    assert!(!branch.is_disqualified());
    assert_eq!(branch.disqualification_reason(), None);

    assert_eq!(coord.glk_promote_branch(bid, &h, NOW).unwrap(), 1);
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().status(),
        BranchStatus::Won
    );
}

// DQ6: the branch registry belongs to the coordinator, not to the parent's
// open, so closing and reopening the parent leaves the branch tracked. The
// reopen uses the same coordinator and the same store, so the handle is
// equal to the original. The marker and the refusal both survive, and a
// discard still succeeds afterwards.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn dq6_marker_survives_parent_close_and_reopen_on_same_instance() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    let seed = CaptureFrame::new(
        "alpha",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(&h, seed, NOW).unwrap();

    let bid = coord.glk_derive_branch("dq6", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();

    coord.close(&h).expect("close the parent");
    let reopened = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
        .expect("reopen the parent over the same store");
    assert_eq!(
        reopened, h,
        "handles are equal across reopens of the same estate"
    );

    let branch = coord
        .branch_handle_for(bid)
        .expect("branch stays tracked across a parent reopen");
    assert!(branch.is_disqualified(), "marker survives the reopen");
    assert_eq!(branch.disqualification_reason(), Some(DQ_REASON));

    let promoted = coord.glk_promote_branch(bid, &reopened, NOW);
    assert!(
        matches!(
            &promoted,
            Err(BranchError::Disqualified { branch_id, reason })
                if *branch_id == bid && reason.as_str() == DQ_REASON
        ),
        "promote into the reopened parent must refuse, got {promoted:?}"
    );

    coord
        .glk_discard_branch(bid, NOW)
        .expect("discard after the reopen");
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().status(),
        BranchStatus::Discarded
    );
}

// DQ7: a blank reason is refused, both the empty string and whitespace only.
// A refused disqualify leaves the branch unmarked.
#[test]
fn dq7_disqualify_refuses_empty_reason() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq7", &h, NOW).unwrap();
    for blank in ["", "   "] {
        let result = coord.glk_disqualify_branch(bid, blank);
        assert!(
            matches!(
                &result,
                Err(BranchError::EmptyDisqualificationReason { branch_id })
                    if *branch_id == bid
            ),
            "blank reason {blank:?} must be refused, got {result:?}"
        );
        let branch = coord.branch_handle_for(bid).unwrap();
        assert!(
            !branch.is_disqualified(),
            "a refused disqualify leaves the branch unmarked"
        );
        assert_eq!(branch.disqualification_reason(), None);
    }
}

// DQ8: a terminal branch cannot be disqualified. The refusal names the
// branch's current status, as promote and merge do (CognitionKit C-5).
#[test]
fn dq8_disqualify_refuses_terminal_branch() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq8", &h, NOW).unwrap();
    coord.glk_discard_branch(bid, NOW).unwrap();

    // Both bindings are Copy, so matching the place by value does not move
    // `result`, and the message can still print it.
    let result = coord.glk_disqualify_branch(bid, DQ_REASON);
    assert!(
        matches!(
            result,
            Err(BranchError::NotActive { branch_id, status })
                if branch_id == bid && status == BranchStatus::Discarded
        ),
        "disqualify on a discarded branch must be NotActive, got {result:?}"
    );
    assert!(!coord.branch_handle_for(bid).unwrap().is_disqualified());
}

// DQ9: the first disqualification wins. A second disqualify is refused and
// carries the ORIGINAL reason, and the stored reason is unchanged.
#[test]
fn dq9_disqualify_twice_keeps_original_reason() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("dq9", &h, NOW).unwrap();
    coord.glk_disqualify_branch(bid, DQ_REASON).unwrap();

    let second = coord.glk_disqualify_branch(bid, "other");
    assert!(
        matches!(
            &second,
            Err(BranchError::Disqualified { branch_id, reason })
                if *branch_id == bid && reason.as_str() == DQ_REASON
        ),
        "second disqualify must carry the original reason, got {second:?}"
    );
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().disqualification_reason(),
        Some(DQ_REASON)
    );
}
