// codechi:test zit
use genius_locus_kit::{AssociateFrame, EstateCoordinator, VerbDispatchError};

use super::support::{capture_drawer, open_one, unregistered_handle, NOW};

// ---------------------------------------------------------------------------
// MARK: - recall_associations
// ---------------------------------------------------------------------------

/// An association created via `associate` appears in `recall_associations`.
///
/// Mirrors the round-trip pattern in Swift VerbSurfaceTests for associations.
/// B-10a: recall_associations is an internal read and writes no trace rows.
#[test]
fn recall_associations_returns_filed_association() {
    let (coord, handle) = open_one();

    // Two drawers are required as association endpoints.
    let d_a = capture_drawer(&coord, &handle, "assoc-endpoint-a");
    let d_b = capture_drawer(&coord, &handle, "assoc-endpoint-b");

    let frame = AssociateFrame {
        a: d_a.clone(),
        b: d_b.clone(),
        weight: 0.75,
    };
    let association = coord
        .associate(&handle, frame, NOW)
        .expect("associate should succeed with valid endpoints");

    let associations = coord
        .recall_associations(&handle)
        .expect("recall_associations should succeed");

    assert_eq!(associations.len(), 1, "one association after one associate call");
    assert_eq!(associations[0].id, association.id, "round-trip id must match");
}

/// Multiple associations all appear in recall_associations, ordered by filed_at ascending.
#[test]
fn recall_associations_returns_all_ordered() {
    let (coord, handle) = open_one();

    let d1 = capture_drawer(&coord, &handle, "a1");
    let d2 = capture_drawer(&coord, &handle, "a2");
    let d3 = capture_drawer(&coord, &handle, "a3");

    let a1 = coord
        .associate(
            &handle,
            AssociateFrame { a: d1.clone(), b: d2.clone(), weight: 0.5 },
            NOW,
        )
        .expect("associate a1-a2");
    let a2 = coord
        .associate(
            &handle,
            AssociateFrame { a: d2.clone(), b: d3.clone(), weight: 0.8 },
            NOW + 1,
        )
        .expect("associate a2-a3");

    let associations = coord
        .recall_associations(&handle)
        .expect("recall_associations");

    assert_eq!(associations.len(), 2);
    // filed_at ascending: a1 (NOW) before a2 (NOW+1).
    assert_eq!(associations[0].id, a1.id, "earlier association is first");
    assert_eq!(associations[1].id, a2.id, "later association is second");
}

/// recall_associations on a fresh estate returns an empty vec (not an error).
#[test]
fn recall_associations_empty_on_fresh_estate() {
    let (coord, handle) = open_one();
    let associations = coord
        .recall_associations(&handle)
        .expect("recall_associations should succeed on fresh estate");
    assert!(associations.is_empty(), "fresh estate has no associations");
}

/// recall_associations on a closed handle raises EstateNotOpen.
#[test]
fn recall_associations_stale_handle_raises_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord.recall_associations(&bad_handle).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "stale handle must raise EstateNotOpen, got: {err:?}"
    );
}
