// codechi:test zit
use super::*;
use crate::error::RecipeRunError;

use super::support::{NOW, all, capture, coord_with_parent};

// CK-FL-1: the lens runs end to end. It computes per-drawer fingerprints,
// excludes the anchor, and ranks the rest by partial-cue similarity. The
// anchor never appears in its own results, and every other memory does.
#[test]
fn ck_fl1_runs_and_excludes_anchor() {
    let (coord, h) = coord_with_parent();
    let anchor = capture(
        &coord,
        &h,
        "the spec for the lattice anchor system",
        "study",
    );
    let b = capture(
        &coord,
        &h,
        "another note about lattice anchors and codes",
        "study",
    );
    let c = capture(&coord, &h, "grocery list eggs milk bread", "kitchen");

    let out = run_partial_cue_recall(&coord, &h, all(), &anchor, CueMode::FeelsLike, 5, NOW)
        .expect("feels-like");
    let ids: Vec<&String> = out.iter().map(|m| &m.id).collect();
    assert!(
        !ids.contains(&&anchor),
        "the anchor is never ranked against itself"
    );
    assert!(
        ids.contains(&&b) && ids.contains(&&c),
        "every other memory is ranked"
    );
    assert_eq!(out.len(), 2);
}

// CK-FL-2: an anchor id outside the recalled set is a substrate error,
// since the cue points at nothing. The detail names AnchorNotInRecalledSetError.
#[test]
fn ck_fl2_unknown_anchor_errors() {
    let (coord, h) = coord_with_parent();
    capture(&coord, &h, "only memory", "study");
    let err =
        run_partial_cue_recall(&coord, &h, all(), "no-such-id", CueMode::AboutThis, 5, NOW)
            .unwrap_err();
    assert!(
        matches!(err, RecipeRunError::Substrate(_)),
        "unknown anchor is a substrate error, got {err:?}"
    );
    // The detail names the error type, so callers can tell it from other substrate faults.
    assert!(
        format!("{err}").contains("AnchorNotInRecalledSetError"),
        "error detail must name AnchorNotInRecalledSetError: {err}"
    );
    assert!(
        format!("{err}").contains("no-such-id"),
        "error detail must carry the anchor_id: {err}"
    );
}
