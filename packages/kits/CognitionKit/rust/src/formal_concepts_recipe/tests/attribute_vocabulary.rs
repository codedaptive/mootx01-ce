// codechi:test rit
// FormalConcepts attribute vocabulary: canonical Swift case names, anchor
// omission and trust names on the per-drawer builder, and the filing facets
// kept as attributes.
use crate::formal_concepts_recipe::run_formal_concepts;
use crate::formal_concepts_recipe::run_formal_concepts_receipt::formal_attributes_for_drawer;
use crate::formal_concepts_recipe::support::{
    NOW,
    capture_drawer,
    capture_rich,
    coord_with_estate,
    default_miner,
    unconfirmed,
};
use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::estate_types::LatticeAnchor;
use substrate_ml::formal_concept_analysis::BoundedConceptMiner;

// CK-FA-3: attribute values use the canonical lowercase case names.
#[test]
fn attribute_values_use_swift_canonical_names() {
    let (coord, h) = coord_with_estate();
    capture_drawer(
        &coord,
        &h,
        "lab",
        ContentKind::StructuredJson,
        CaptureChannel::ImportedFile,
    );
    let out = run_formal_concepts(&coord, &h, unconfirmed(), default_miner(), NOW).unwrap();
    // A single drawer at min_support 1 yields at least one concept.
    assert!(!out.concepts.is_empty());
    for concept in &out.concepts {
        for intent_str in &concept.intent {
            // Canonical names: "structuredJSON" and "importedFile", not the Rust variant names.
            if intent_str.contains("kind=") {
                assert!(
                    !intent_str.contains("StructuredJson"),
                    "must use Swift name: {intent_str}"
                );
            }
            if intent_str.contains("channel=") {
                assert!(
                    !intent_str.contains("ImportedFile"),
                    "must use Swift name: {intent_str}"
                );
                assert!(
                    intent_str.contains("importedFile"),
                    "must use Swift name: {intent_str}"
                );
            }
        }
    }
}

// CK-FA-7: anchor omission and trust vocabulary, tested on the builder.
// Capture forbids an empty udc_code (spec I-5), so the unanchored row is
// built directly. An absent anchor is omitted, never emitted as an empty
// attribute. A non-default trust maps to its canonical name.
#[test]
fn absent_anchors_omit_udc_qid_and_trust_maps_canonically() {
    // Unanchored: empty udc, no qid, default (verbatim) trust.
    let unanchored = Drawer::new("d1", "x", "w", "t", NOW, "v1");
    let bare = formal_attributes_for_drawer(&unanchored);
    assert!(
        !bare.iter().any(|a| a.key == "udc"),
        "empty udc_code emits no udc attribute"
    );
    assert!(
        !bare.iter().any(|a| a.key == "qid"),
        "None wikidata_qid emits no qid attribute"
    );
    assert!(bare
        .iter()
        .any(|a| a.key == "trust" && a.value == "verbatim"));

    // Anchored + non-default trust (canonical = raw 3 at adjective bits 18–23).
    let mut anchored = Drawer::new("d2", "y", "w", "t", NOW, "v1");
    anchored.adjective_bitmap = Trust::Canonical.raw_value() << 18;
    anchored.udc_code = "530".to_string();
    anchored.wikidata_qid = Some("Q11397".to_string());
    let full = formal_attributes_for_drawer(&anchored);
    assert!(full.iter().any(|a| a.key == "udc" && a.value == "530"));
    assert!(full.iter().any(|a| a.key == "qid" && a.value == "Q11397"));
    assert!(full
        .iter()
        .any(|a| a.key == "trust" && a.value == "canonical"));
}

// CK-FA-9: the filing facets stay in the output as attributes.
#[test]
fn filing_facets_retained() {
    let (coord, h) = coord_with_estate();
    let study_d = capture_rich(
        &coord,
        &h,
        "study",
        ContentKind::Code,
        CaptureChannel::Voiced,
        AdjectiveSensitivity::Normal,
        LatticeAnchor::udc("600"),
    );
    let expected_room = format!("locus.room={}", study_d.parent_node_id);
    let out = run_formal_concepts(
        &coord,
        &h,
        unconfirmed(),
        BoundedConceptMiner::new(1, 8, 16),
        NOW,
    )
    .unwrap();
    let all: Vec<&String> = out.concepts.iter().flat_map(|c| c.intent.iter()).collect();
    assert!(all.iter().any(|s| *s == "locus.kind=code"));
    assert!(all.iter().any(|s| *s == "locus.channel=voiced"));
    assert!(all.iter().any(|s| **s == expected_room));
}
