// codechi:test rit
// brain/fact_extraction_duty/fact_review_vector_tests.rs — the fact review
// vectors' operational-bitmap cases.

use fact_extraction_kit::contract::{FactAssertionKind, FactExtractorKind};

use super::*;

/// The `operational_bitmap` section of the shared fact review vectors
/// (`Tests/Conformance/fact_review_v1.json`).
#[test]
fn the_duty_stores_every_extracted_fact_provisional() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/fact_review_v1.json");
    let vector: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    for case in vector["operational_bitmap"].as_array().unwrap() {
        let kind = if case["extractor_kind"] == "foundation_model" { FactExtractorKind::FoundationModel } else { FactExtractorKind::SpecializedModel };
        let assertion = match case["assertion"].as_str().unwrap() {
            "inferred" => FactAssertionKind::Inferred,
            "hypothesized" => FactAssertionKind::Hypothesized,
            _ => FactAssertionKind::Asserted,
        };
        let bitmap = fact_operational_bitmap(kind, assertion, case["confidence"].as_f64().unwrap(),
            fact_extraction_kit::FactJudgeSource::Local);
        assert_eq!(bitmap, case["bitmap"].as_i64().unwrap(), "{case}");
        assert_ne!(bitmap & locus_kit::kg_fact::KGFact::PROVISIONAL_MASK, 0);
    }
}

/// Bit 16 is set exactly when the Jev judge decided the fact, and changes
/// nothing else.
#[test]
fn the_jev_judge_sets_bit_16_and_nothing_else() {
    use fact_extraction_kit::FactJudgeSource;
    for confidence in [0.5, 0.75, 0.89, 0.97] {
        let local = fact_operational_bitmap(FactExtractorKind::SpecializedModel, FactAssertionKind::Asserted,
            confidence, FactJudgeSource::Local);
        let jev = fact_operational_bitmap(FactExtractorKind::SpecializedModel, FactAssertionKind::Asserted,
            confidence, FactJudgeSource::Jev);
        assert_eq!(local & locus_kit::kg_fact::KGFact::JUDGED_BY_JEV_MASK, 0);
        assert_eq!(jev, local | locus_kit::kg_fact::KGFact::JUDGED_BY_JEV_MASK);
        let mut fact = locus_kit::kg_fact::KGFact::new("f".into(), "s".into(), "p".into(), "o".into(), String::new(), 0);
        fact.operational_bitmap = jev;
        assert!(fact.is_judged_by_jev());
    }
}
