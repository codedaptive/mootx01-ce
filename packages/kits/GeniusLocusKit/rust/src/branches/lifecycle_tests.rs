// codechi:test zit
// lifecycle_tests.rs — branch lifecycle unit tests: derive, capture isolation,
// promote, merge, branch-of-branch, discard and the tracked-branch lookup.

use uuid::Uuid;

use super::test_support::{all_frame, branch_capture, coord_with_parent, NOW};
use super::{BranchError, BranchStatus};

// BR-1: glk_derive_branch snapshots all parent rows; the parent is
// untouched (GLK SPEC I-7).
#[test]
fn br1_derive_snapshots_parent() {
    let (mut coord, h) = coord_with_parent(&["alpha", "beta"]);
    let bid = coord.glk_derive_branch("b1", &h, NOW).unwrap();
    let branch = coord.branch_handle_for(bid).unwrap();
    assert_eq!(
        branch.recall(NOW).len(),
        2,
        "branch starts with the 2 parent rows"
    );
    assert_eq!(branch.lineage_depth, 1);
    assert_eq!(branch.status(), BranchStatus::Active);
    // GLK SPEC I-7: parent unchanged by derivation.
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 2);
}

// BR-2: a branch capture is isolated; compareToParent reports it as
// new-in-branch; the parent stays untouched (GLK SPEC I-7).
#[test]
fn br2_branch_capture_isolated_and_diffed() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("b2", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    let branch = coord.branch_handle_for(bid).unwrap();
    assert_eq!(branch.recall(NOW).len(), 2);
    let diff = branch.compare_to_parent(NOW);
    assert_eq!(diff.new_in_branch.len(), 1);
    assert!(diff.withdrawn_in_branch.is_empty());
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        1,
        "I-7: parent untouched"
    );
}

// BR-3: promote moves only post-derivation rows into the parent; status
// -> Won.
#[test]
// slow: the coordinator capture path writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn br3_promote_moves_new_rows_and_wins() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("b3", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    branch_capture(&coord, bid, "delta");
    let promoted = coord.glk_promote_branch(bid, &h, NOW).unwrap();
    assert_eq!(promoted, 2);
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().status(),
        BranchStatus::Won
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        3,
        "parent + 2 promoted"
    );
}

// BR-4: merge cherry-picks by id; unknown ids skipped; status -> Merged.
#[test]
fn br4_merge_cherry_picks() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("b4", &h, NOW).unwrap();
    let g = branch_capture(&coord, bid, "gamma");
    branch_capture(&coord, bid, "delta");
    let report = coord
        .glk_merge_drawers(&[g.clone(), "no-such-id".to_string()], bid, &h, NOW)
        .unwrap();
    assert_eq!(report.merged, vec![g]);
    assert_eq!(report.skipped, vec!["no-such-id".to_string()]);
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().status(),
        BranchStatus::Merged
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        2,
        "parent + 1 merged"
    );
}

// BR-5: branch-of-branch increments lineage depth and snapshots the
// parent branch's current rows.
#[test]
fn br5_branch_of_branch_lineage_depth() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let b1 = coord.glk_derive_branch("b1", &h, NOW).unwrap();
    branch_capture(&coord, b1, "gamma");
    let b2 = coord.glk_derive_branch_from_branch("b2", b1, NOW).unwrap();
    let child = coord.branch_handle_for(b2).unwrap();
    assert_eq!(child.lineage_depth, 2);
    assert_eq!(
        child.recall(NOW).len(),
        2,
        "child snapshots parent branch's 2 rows"
    );
}

// BR-6: discard retains rows; parent untouched. And an untracked branch
// id is rejected.
#[test]
fn br6_discard_and_not_tracked_guard() {
    let (mut coord, h) = coord_with_parent(&["alpha"]);
    let bid = coord.glk_derive_branch("b6", &h, NOW).unwrap();
    branch_capture(&coord, bid, "gamma");
    coord.glk_discard_branch(bid, NOW).unwrap();
    // The status shell is retained so a later promote or merge is refused
    // as NotActive (CognitionKit C-5), but the heavy row store is released
    // on discard.
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().status(),
        BranchStatus::Discarded
    );
    assert_eq!(
        coord.branch_handle_for(bid).unwrap().recall(NOW).len(),
        0,
        "rows released on discard (only the status shell is retained)"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        1,
        "I-7: parent untouched"
    );

    let bogus = Uuid::new_v4();
    match coord.glk_promote_branch(bogus, &h, NOW) {
        Err(BranchError::NotTracked { branch_id }) => assert_eq!(branch_id, bogus),
        other => panic!("expected NotTracked, got {other:?}"),
    }
}

#[test]
fn branch_handle_for_an_unknown_id_is_nil() {
    let (mut coord, handle) = coord_with_parent(&[]);
    let known = coord.glk_derive_branch("known", &handle, NOW).unwrap();
    let unknown = Uuid::new_v4();
    assert_ne!(known, unknown);
    assert!(coord.branch_handle_for(known).is_some());
    assert!(coord.branch_handle_for(unknown).is_none());
}
