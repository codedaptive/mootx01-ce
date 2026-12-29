// codechi:test rit
//! The learn verb and the non-drawer recall surfaces (CO-10 to CO-16).
use super::*;
use super::support::*;

// -----------------------------------------------------------------
// Non-drawer recall — smoke tests.
// These unit tests verify the handle-validation and empty-estate posture
// for the non-drawer recall surfaces. Write-then-read round-trip tests
// live in tests/non_drawer_recall_parity.rs.
//
// CO-10: learn writes a LearnedReference end-to-end.
// See co10_learn_writes_genuine_reference.
// CO-10b: learn with an empty reference handle fails loud (InvalidContent).
// CO-11 through CO-15: recall_* surfaces return Ok(empty vec) on a fresh estate.
// CO-16: stale handle always surfaces EstateNotOpen before verb dispatch.
// -----------------------------------------------------------------

fn sample_learn_frame(handle: &str) -> GlkLearnFrame {
    let source = locus_kit::source_catalog_entry::SourceCatalogEntry::new(
        "src-1",
        locus_kit::source_catalog_entry::SourceKind::User,
        "https://example.com",
        LatticeAnchor::udc("004"),
        NOW,
        "cataloger",
    );
    GlkLearnFrame::new(source, handle)
}

// CO-10: learn succeeds end-to-end: it derives the reference's anchor
// from the source catalog entry and persists it.
#[test]
fn co10_learn_writes_genuine_reference() {
    let (coord, h) = open_one();
    let reference = coord
        .learn(&h, sample_learn_frame("https://example.com/page"), NOW + 100_000)
        .expect("learn should succeed");
    assert_eq!(reference.lattice_anchor.udc_code, "004");
    assert!(!reference.lattice_anchor.udc_code.is_empty());
    assert_eq!(reference.source_catalog_id, "src-1");
    // The reference is recallable through the recall surface.
    let refs = coord.recall_learned_references(&h).expect("recall");
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].handle, "https://example.com/page");
}

// CO-10b: learn with an empty reference handle fails loud with the
// typed verb error mapped from InvalidContent — fail loud ONLY on
// genuinely invalid input.
#[test]
fn co10b_learn_with_empty_handle_fails_loud() {
    let (coord, h) = open_one();
    let err = coord.learn(&h, sample_learn_frame(""), NOW).unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::Verb(_)),
        "learn (empty handle) must fail loud with a verb error, got: {:?}",
        err
    );
}

// CO-11: recall_kg_facts returns Ok(empty vec) on a fresh in-memory estate,
// read through the DrawerStore all_kg_facts() accessor.
#[test]
fn co11_recall_kg_facts_returns_empty_vec_on_fresh_estate() {
    let (coord, h) = open_one();
    let facts = coord.recall_kg_facts(&h).expect("recall_kg_facts should succeed");
    assert!(facts.is_empty(), "fresh estate has no kg-facts");
}

// CO-12: recall_diary_entries returns Ok(empty vec) on a fresh in-memory
// estate, read through the DrawerStore all_diary_entries() accessor.
#[test]
fn co12_recall_diary_entries_returns_empty_vec_on_fresh_estate() {
    let (coord, h) = open_one();
    let entries = coord.recall_diary_entries(&h).expect("recall_diary_entries should succeed");
    assert!(entries.is_empty(), "fresh estate has no diary entries");
}

// CO-13: recall_proposals returns Ok(empty vec) on a fresh in-memory
// estate, read through the DrawerStore all_proposals() accessor.
#[test]
fn co13_recall_proposals_returns_empty_vec_on_fresh_estate() {
    let (coord, h) = open_one();
    let proposals = coord.recall_proposals(&h).expect("recall_proposals should succeed");
    assert!(proposals.is_empty(), "fresh estate has no proposals");
}

// CO-14: recall_associations returns Ok(empty vec) on a fresh in-memory
// estate, read through the DrawerStore all_associations() accessor.
#[test]
fn co14_recall_associations_returns_empty_vec_on_fresh_estate() {
    let (coord, h) = open_one();
    let associations = coord.recall_associations(&h).expect("recall_associations should succeed");
    assert!(associations.is_empty(), "fresh estate has no associations");
}

// CO-15: recall_learned_references returns Ok(empty vec) on a fresh
// in-memory estate, read through the DrawerStore all_learned_references() accessor.
#[test]
fn co15_recall_learned_references_returns_empty_vec_on_fresh_estate() {
    let (coord, h) = open_one();
    let refs = coord.recall_learned_references(&h).expect("recall_learned_references should succeed");
    assert!(refs.is_empty(), "fresh estate has no learned references");
}

// CO-16: verbs on a closed handle raise EstateNotOpen. Handle validation
// (estate_for_verb) runs before any verb dispatch, so a stale handle always wins.
#[test]
fn co16_stubs_on_closed_handle_raise_estate_not_open() {
    let (mut coord, h) = open_one();
    coord.close(&h).expect("close");

    assert_eq!(
        coord.learn(&h, sample_learn_frame("h"), NOW).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
    assert_eq!(
        coord.recall_kg_facts(&h).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
    assert_eq!(
        coord.recall_diary_entries(&h).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
    assert_eq!(
        coord.recall_proposals(&h).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
    assert_eq!(
        coord.recall_associations(&h).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
    assert_eq!(
        coord.recall_learned_references(&h).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
}
