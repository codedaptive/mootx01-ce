// codechi:test rit
use genius_locus_kit::{
    EstateCoordinator,
    // LearnFrame is the GLK-level verb boundary type — imported here so the
    // learn→recall round-trip test exercises the public-facing API, not the
    // LocusKit-internal LocusLearnFrame below the dispatch boundary.
    LearnFrame,
    VerbDispatchError,
};
use locus_kit::{
    estate_types::LatticeAnchor,
    source_catalog_entry::{SourceCatalogEntry, SourceKind},
};

use super::support::{open_one, unregistered_handle, NOW};

// ---------------------------------------------------------------------------
// MARK: - recall_learned_references
// ---------------------------------------------------------------------------
//
// The `learn` write path is live: it derives the reference's genuine lattice
// anchor from its SourceCatalogEntry and persists it. The recall surface
// (recall_learned_references) delegates to Estate::all_learned_references.
//
// Tests verify:
//   1. Empty result on a fresh estate (the recall surface is live and does not crash).
//   2. Stale handle raises EstateNotOpen (handle validation runs before any dispatch).
//   3. A learn→recall round-trip returns the genuine reference (write side is live).

/// recall_learned_references on a fresh estate returns an empty vec (not an error).
///
/// CO-15 promoted to integration level. Both surfaces are live: recall reads
/// through to the estate, and the write side (learn) persists genuine
/// references (see learn_then_recall_round_trips_genuine_reference).
#[test]
fn recall_learned_references_empty_on_fresh_estate() {
    let (coord, handle) = open_one();
    let refs = coord
        .recall_learned_references(&handle)
        .expect("recall_learned_references should succeed on fresh estate");
    assert!(refs.is_empty(), "fresh estate has no learned references");
}

/// recall_learned_references on a closed handle raises EstateNotOpen.
///
/// Handle validation runs before any verb dispatch — the same guard pattern
/// as recall_proposals and recall_associations.
#[test]
fn recall_learned_references_stale_handle_raises_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord.recall_learned_references(&bad_handle).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "stale handle must raise EstateNotOpen, got: {err:?}"
    );
}

/// `learn` writes a genuine reference and `recall_learned_references` reads it
/// back — the full write→read round-trip. The reference's anchor is the
/// source's genuine anchor (never a sentinel), proving the write side is live.
#[test]
fn learn_then_recall_round_trips_genuine_reference() {
    let (coord, handle) = open_one();
    let source = SourceCatalogEntry::new(
        "src-1",
        SourceKind::User,
        "https://example.com",
        LatticeAnchor::udc("004"),
        NOW,
        "cataloger",
    );
    let frame = LearnFrame::new(source, "https://example.com/page");
    let reference = coord
        .learn(&handle, frame, NOW)
        .expect("learn should succeed");
    assert_eq!(reference.lattice_anchor.udc_code, "004");
    assert!(!reference.lattice_anchor.udc_code.is_empty());

    let refs = coord
        .recall_learned_references(&handle)
        .expect("recall_learned_references should succeed");
    assert_eq!(refs.len(), 1, "the learned reference must be recallable");
    assert_eq!(refs[0].handle, "https://example.com/page");
    assert_eq!(refs[0].source_catalog_id, "src-1");
}
