// codechi:test rit
// FormalConcepts mining over an estate: an empty estate, cohorts yielding
// concepts in support order, populated extents, and determinism.
use crate::formal_concepts_recipe::run_formal_concepts;
use crate::formal_concepts_recipe::support::{
    NOW,
    capture_drawer,
    coord_with_estate,
    default_miner,
    unconfirmed,
};
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use substrate_ml::formal_concept_analysis::BoundedConceptMiner;

// CK-FA-1: empty estate: no drawers, no concepts.
#[test]
fn empty_estate_yields_no_concepts() {
    let (coord, h) = coord_with_estate();
    let out = run_formal_concepts(&coord, &h, unconfirmed(), default_miner(), NOW).unwrap();
    assert!(out.concepts.is_empty());
    assert_eq!(out.drawer_count, 0);
}

// CK-FA-2: two disjoint cohorts produce at least two concepts.
#[test]
fn two_cohorts_yield_concepts() {
    let (coord, h) = coord_with_estate();
    for _ in 0..3 {
        capture_drawer(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
    }
    for _ in 0..2 {
        capture_drawer(
            &coord,
            &h,
            "work",
            ContentKind::Code,
            CaptureChannel::Voiced,
        );
    }
    let out = run_formal_concepts(
        &coord,
        &h,
        unconfirmed(),
        BoundedConceptMiner::new(2, 8, 10),
        NOW,
    )
    .unwrap();
    assert_eq!(out.drawer_count, 5);
    assert!(out.concepts.len() >= 2);
    for i in 1..out.concepts.len() {
        assert!(out.concepts[i - 1].support >= out.concepts[i].support);
    }
}

// CK-FA-4: extent drawer IDs are populated.
#[test]
fn concept_extent_has_drawer_ids() {
    let (coord, h) = coord_with_estate();
    for _ in 0..2 {
        capture_drawer(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
    }
    let out = run_formal_concepts(&coord, &h, unconfirmed(), default_miner(), NOW).unwrap();
    assert!(!out.concepts.is_empty());
    for concept in &out.concepts {
        assert!(!concept.extent_drawer_ids.is_empty());
    }
}

// CK-FA-5: determinism: same estate, same output twice.
#[test]
fn concepts_are_deterministic() {
    let (coord, h) = coord_with_estate();
    for _ in 0..3 {
        capture_drawer(
            &coord,
            &h,
            "study",
            ContentKind::Prose,
            CaptureChannel::Typed,
        );
        capture_drawer(
            &coord,
            &h,
            "work",
            ContentKind::Code,
            CaptureChannel::Voiced,
        );
    }
    let first = run_formal_concepts(&coord, &h, unconfirmed(), default_miner(), NOW).unwrap();
    let second = run_formal_concepts(&coord, &h, unconfirmed(), default_miner(), NOW).unwrap();
    assert_eq!(first.concepts.len(), second.concepts.len());
    for (a, b) in first.concepts.iter().zip(second.concepts.iter()) {
        assert_eq!(a.intent, b.intent);
        assert_eq!(a.support, b.support);
    }
}
