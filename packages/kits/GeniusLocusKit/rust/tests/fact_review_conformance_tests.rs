// codechi:test zit
//! Shared fact review vectors (contract 2.0.0 C17), run by both ports (Swift:
//! `Tests/GeniusLocusKitTests/FactReviewConformanceTests.swift`). The duty's
//! `operational_bitmap` section runs as a unit test beside
//! `fact_operational_bitmap`, which is crate-private.
use genius_locus_kit::fact_confidence_floor_text;
use serde_json::Value;
use std::path::Path;

fn vector() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/fact_review_v1.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn a_floor_is_stored_and_shown_as_the_vector_text() {
    for case in vector()["floor_text"].as_array().unwrap() {
        assert_eq!(fact_confidence_floor_text(case["value"].as_f64().unwrap()), case["text"].as_str().unwrap(), "{case}");
    }
}
