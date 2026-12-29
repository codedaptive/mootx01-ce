// codechi:test rit
//! The discard list of the by-id promotion (`confirm_migration_promotion_by_id`): a
//! named disqualified loser is discarded, every outcome status is reported, duplicate
//! ids collapse, and outcomes are sorted by id text.

use genius_locus_kit::branches::BranchStatus;
use uuid::Uuid;

use crate::migration_live::support::{all_frame, branch_of, coord_with_parent, run_plan, NOW};
use crate::migration_live::{
    confirm_migration_promotion_by_id, MigrationDiscardOutcome, MigrationDiscardStatus,
};

// K1-F (by id): a by-id promotion that names a disqualified loser discards it. The
// outcome is Discarded and the marker is cleared. The clean winner is promoted.
#[test]
fn ck_k1_f_by_id_confirm_discards_named_disqualified_loser() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    let dq_id = branch_of(&lossy, "lossy");
    let winner_id = branch_of(&clean, "clean");

    let outcomes =
        confirm_migration_promotion_by_id(&mut coord, winner_id, &[dq_id], &h, NOW)
            .expect("promote the clean winner");
    assert_eq!(
        outcomes,
        vec![MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::Discarded,
        }]
    );

    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.status(), BranchStatus::Discarded);
    assert!(!dq.is_disqualified(), "discard clears the marker");
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        2,
        "the clean winner's two entries are promoted"
    );
}

// Gap: a by-id promotion reports every status in one vector. The winner is
// WinnerSkipped, an untracked id is Unknown, a branch discarded earlier is
// AlreadyDiscarded, and a disqualified loser is Discarded. The vector is sorted by
// id text.
#[test]
fn ck_k1_g_by_id_outcomes_cover_every_status_sorted() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    let old = run_plan(&mut coord, h, "old", &[("e1", "alpha")]);
    let dq_id = branch_of(&lossy, "lossy");
    let winner_id = branch_of(&clean, "clean");
    let old_id = branch_of(&old, "old");
    coord.glk_discard_branch(old_id, NOW).expect("pre-discard");
    let unknown = Uuid::new_v4();

    let outcomes = confirm_migration_promotion_by_id(
        &mut coord,
        winner_id,
        &[winner_id, dq_id, unknown, old_id],
        &h,
        NOW,
    )
    .expect("promote the clean winner");

    let mut expected = vec![
        MigrationDiscardOutcome {
            branch_id: winner_id,
            status: MigrationDiscardStatus::WinnerSkipped,
        },
        MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::Discarded,
        },
        MigrationDiscardOutcome {
            branch_id: unknown,
            status: MigrationDiscardStatus::Unknown,
        },
        MigrationDiscardOutcome {
            branch_id: old_id,
            status: MigrationDiscardStatus::AlreadyDiscarded,
        },
    ];
    expected.sort_by_key(|o| o.branch_id.to_string());
    assert_eq!(outcomes, expected);
}

// Duplicate ids collapse to one outcome per distinct id. The winner's id is
// WinnerSkipped, and the disqualified loser, named twice, is Discarded once.
// The vector is sorted by id text.
#[test]
fn ck_k1_g_by_id_duplicate_ids_collapse_to_one_outcome() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    let dq_id = branch_of(&lossy, "lossy");
    let winner_id = branch_of(&clean, "clean");

    let outcomes = confirm_migration_promotion_by_id(
        &mut coord,
        winner_id,
        &[dq_id, dq_id, winner_id, winner_id],
        &h,
        NOW,
    )
    .expect("promote the clean winner");

    let mut expected = vec![
        MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::Discarded,
        },
        MigrationDiscardOutcome {
            branch_id: winner_id,
            status: MigrationDiscardStatus::WinnerSkipped,
        },
    ];
    expected.sort_by_key(|o| o.branch_id.to_string());
    assert_eq!(outcomes, expected);
}
