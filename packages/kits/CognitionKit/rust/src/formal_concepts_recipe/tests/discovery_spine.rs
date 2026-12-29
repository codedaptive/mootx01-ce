// codechi:test rit
// FormalConcepts discovery spine: drawers sharing trust and lattice anchors
// fuse into one concept whatever their filing, and recall clearance scopes
// which concepts a caller can reach.
use crate::formal_concepts_recipe::support::{
    NOW,
    capture_rich,
    coord_with_estate,
    unconfirmed,
    unconfirmed_at_most,
};
use crate::formal_concepts_recipe::{run_formal_concepts, FormalConceptsOutput};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::estate_types::LatticeAnchor;
use substrate_ml::formal_concept_analysis::BoundedConceptMiner;

// CK-FA-6: two drawers filed differently (room, kind, channel) but sharing
// the spine (trust, udc, qid) fuse into one concept.
#[test]
fn discovery_groups_by_trust_and_lattice() {
    let (coord, h) = coord_with_estate();
    let d1 = capture_rich(
        &coord,
        &h,
        "study",
        ContentKind::Prose,
        CaptureChannel::Typed,
        AdjectiveSensitivity::Normal,
        LatticeAnchor::new("530", None, Some("Q11397".into()), None),
    );
    let id1 = d1.id.clone();
    let d2 = capture_rich(
        &coord,
        &h,
        "work",
        ContentKind::Code,
        CaptureChannel::Voiced,
        AdjectiveSensitivity::Normal,
        LatticeAnchor::new("530", None, Some("Q11397".into()), None),
    );
    let id2 = d2.id.clone();
    let out = run_formal_concepts(
        &coord,
        &h,
        unconfirmed(),
        BoundedConceptMiner::new(2, 8, 16),
        NOW,
    )
    .unwrap();

    let concept = out
        .concepts
        .iter()
        .find(|c| {
            c.extent_drawer_ids.len() == 2
                && c.extent_drawer_ids.contains(&id1)
                && c.extent_drawer_ids.contains(&id2)
        })
        .expect("a concept spanning both drawers must exist");
    assert_eq!(concept.support, 2);
    assert!(concept.intent.iter().any(|s| s == "locus.trust=verbatim"));
    assert!(concept.intent.iter().any(|s| s == "locus.udc=530"));
    assert!(concept.intent.iter().any(|s| s == "locus.qid=Q11397"));
    // Grouping follows the spine, not filing: facets the two drawers disagree
    // on cannot appear in the shared intent.
    assert!(
        !concept
            .intent
            .iter()
            .any(|s| s.starts_with("locus.room=")),
        "room facet must not appear in shared intent when rooms differ"
    );
    assert!(!concept.intent.iter().any(|s| s == "locus.kind=prose"));
    assert!(!concept.intent.iter().any(|s| s == "locus.kind=code"));
}

// CK-FA-8: clearance. Recall is the gate; different sensitivity ceilings
// produce different concept sets (a secret-only concept is unreachable for
// the lower-clearance caller).
#[test]
fn clearance_scopes_concepts() {
    let (coord, h) = coord_with_estate();
    for _ in 0..2 {
        capture_rich(
            &coord,
            &h,
            "open",
            ContentKind::Prose,
            CaptureChannel::Typed,
            AdjectiveSensitivity::Normal,
            LatticeAnchor::udc("0"),
        );
    }
    for _ in 0..2 {
        capture_rich(
            &coord,
            &h,
            "vault",
            ContentKind::Prose,
            CaptureChannel::Typed,
            AdjectiveSensitivity::Secret,
            LatticeAnchor::udc("0"),
        );
    }

    let low = run_formal_concepts(
        &coord,
        &h,
        unconfirmed_at_most(AdjectiveSensitivity::Normal),
        BoundedConceptMiner::new(1, 8, 16),
        NOW,
    )
    .unwrap();
    let high = run_formal_concepts(
        &coord,
        &h,
        unconfirmed_at_most(AdjectiveSensitivity::Secret),
        BoundedConceptMiner::new(1, 8, 16),
        NOW,
    )
    .unwrap();

    let has_secret = |o: &FormalConceptsOutput| {
        o.concepts
            .iter()
            .any(|c| c.intent.iter().any(|s| s == "locus.sensitivity=secret"))
    };
    assert!(!has_secret(&low));
    assert!(has_secret(&high));
    assert!(low.drawer_count < high.drawer_count);
}
