// codechi:test zit
use super::support::{basic_capture, make_estate};
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

// -----------------------------------------------------------------------
// reanchor rejects empty / whitespace-only to_wing
//
// An empty string would persist as a nameless wing node, which `capture`
// refuses to create.
// -----------------------------------------------------------------------

#[test]
fn estate_reanchor_empty_wing_returns_invalid_content() {
    // An empty string wing must be rejected; mirrors the capture-path guard.
    let estate = make_estate();
    let d = basic_capture(&estate, "empty wing guard", "room-a", "000");
    let err = estate
        .reanchor_at(&d.id, None, Some(""), None, 1_700_000_500)
        .unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "expected InvalidContent for empty to_wing, got {err:?}"
    );
}

#[test]
fn estate_reanchor_empty_room_returns_invalid_content() {
    // An empty room is the container-fingerprint wing-rollup sentinel and
    // is excluded from room-level enumeration, so a row reanchored to ""
    // is hidden from pruned recall. Reject it, mirroring the capture guard.
    let estate = make_estate();
    let d = basic_capture(&estate, "empty room guard", "room-a", "000");
    let err = estate.reanchor_at(&d.id, Some(""), None, None, 1_700_000_500).unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "expected InvalidContent for empty to_room, got {err:?}"
    );
}

#[test]
fn estate_reanchor_empty_udc_returns_invalid_content() {
    // An empty lattice code violates the I-5 anchor invariant.
    let estate = make_estate();
    let d = basic_capture(&estate, "empty udc guard", "room-a", "000");
    let anchor = LatticeAnchor {
        udc_code: String::new(),
        udc_facets: None,
        wikidata_qid: None,
        wikidata_qids_secondary: None,
    };
    let err = estate.reanchor_at(&d.id, None, None, Some(anchor), 1_700_000_500).unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "expected InvalidContent for empty udc_code, got {err:?}"
    );
}

#[test]
fn estate_reanchor_whitespace_wing_returns_invalid_content() {
    // A whitespace-only string is equivalent to empty for wing names.
    let estate = make_estate();
    let d = basic_capture(&estate, "whitespace wing guard", "room-a", "000");
    let err = estate
        .reanchor_at(&d.id, None, Some("   "), None, 1_700_000_500)
        .unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "expected InvalidContent for whitespace-only to_wing, got {err:?}"
    );
}

#[test]
fn estate_reanchor_valid_nonempty_wing_is_accepted() {
    // The empty-wing guard must not block legitimate wing moves.
    let estate = make_estate();
    let d = basic_capture(&estate, "valid wing move", "room-a", "000");
    estate
        .reanchor_at(&d.id, None, Some("Personal"), None, 1_700_000_500)
        .expect("non-empty to_wing must succeed");
}
