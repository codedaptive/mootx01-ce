// codechi:test zit
//! P11 typed canonical values shared with the Swift normalizer fixture.

use fact_extraction_kit::{
    CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer, CanonicalFactPolarity,
    CanonicalFactRejection, CanonicalTemporalPrecision, FactCandidate, FactShapeCatalog,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture { entries: Vec<Entry> }
#[derive(Deserialize)]
struct Entry {
    key: String,
    candidate: FactCandidate,
    polarity: CanonicalFactPolarity,
    modality: CanonicalFactModality,
    attribution: Option<String>,
    outcome: String,
    #[serde(rename = "normalizedValue")]
    normalized_value: Option<String>,
    precision: Option<String>,
    #[serde(rename = "shapeID")]
    shape_id: Option<String>,
}

fn fixture() -> Fixture {
    let mut fixture:Fixture=serde_json::from_str(include_str!("../../Tests/Conformance/p11_canonical_facts.json"))
        .expect("shared P11 canonical fact fixture");
    let calendar:Fixture=serde_json::from_str(include_str!("../../Tests/Conformance/p11_calendar_facts.json"))
        .expect("shared P11 calendar fixture");
    fixture.entries.extend(calendar.entries);fixture
}

#[test]
fn fixture_candidates_preserve_partial_dates_polarity_modality_and_attribution() {
    let fixture = fixture();
    assert_eq!(FactShapeCatalog::CATALOG_ID, "fact-shapes-development-v1");
    assert!(FactShapeCatalog::contains("birthday", "birthday_on"));
    assert!(FactShapeCatalog::contains("work", "works_at"));

    for entry in fixture.entries {
        let result = CanonicalFactNormalizer::normalize(CanonicalFactInput {
            candidate: &entry.candidate,
            polarity: entry.polarity,
            modality: entry.modality,
            attribution: entry.attribution.clone(),
        });
        if entry.outcome == "accepted" {
            let value = result.unwrap_or_else(|error| panic!("{} rejected: {error:?}", entry.key));
            assert_eq!(Some(value.normalized_value.as_str()), entry.normalized_value.as_deref(), "{}", entry.key);
            assert_eq!(value.temporal_precision.map(precision_name).as_deref(), entry.precision.as_deref(), "{}", entry.key);
            assert_eq!(Some(value.shape_id.as_str()), entry.shape_id.as_deref(), "{}", entry.key);
            assert_eq!(value.predicate_id, entry.candidate.predicate, "{}", entry.key);
            assert_eq!(value.assertion_kind, entry.candidate.assertion_kind, "{}", entry.key);
            assert_eq!(value.polarity, entry.polarity, "{}", entry.key);
            assert_eq!(value.modality, entry.modality, "{}", entry.key);
            assert_eq!(value.attribution, entry.attribution, "{}", entry.key);
            assert_eq!(value.catalog_digest, FactShapeCatalog::DIGEST);
            assert_eq!(value.payload_version, 1);
        } else {
            let expected = match entry.outcome.as_str() {
                "invalidCalendarValue" => CanonicalFactRejection::InvalidCalendarValue,
                "unsupportedPredicate" => CanonicalFactRejection::UnsupportedPredicate,
                other => panic!("unknown rejection in fixture: {other}"),
            };
            assert_eq!(result.unwrap_err(), expected, "{}", entry.key);
        }
    }
}

fn precision_name(value: CanonicalTemporalPrecision) -> &'static str {
    match value {
        CanonicalTemporalPrecision::Day => "day",
        CanonicalTemporalPrecision::Minute => "minute",
        CanonicalTemporalPrecision::Second => "second",
        CanonicalTemporalPrecision::MonthDay => "monthDay",
        CanonicalTemporalPrecision::Month => "month",
        CanonicalTemporalPrecision::Year => "year",
    }
}

#[test]
fn negative_and_hypothetical_dates_remain_typed_without_becoming_positive_facts() {
    let fixture = fixture();
    let negative = fixture.entries.iter().find(|entry| entry.key == "birthday-negative").unwrap();
    let value = CanonicalFactNormalizer::normalize(CanonicalFactInput {
        candidate: &negative.candidate,
        polarity: CanonicalFactPolarity::Negative,
        modality: CanonicalFactModality::Factual,
        attribution: None,
    }).expect("negative date remains canonical");
    assert_eq!(value.normalized_value, "1988-05-02");
    assert_eq!(value.temporal_precision, Some(CanonicalTemporalPrecision::Day));
    assert_eq!(value.polarity, CanonicalFactPolarity::Negative);

    let hypothetical = fixture.entries.iter().find(|entry| entry.key == "birthday-hypothetical").unwrap();
    let value = CanonicalFactNormalizer::normalize(CanonicalFactInput {
        candidate: &hypothetical.candidate,
        polarity: CanonicalFactPolarity::Positive,
        modality: CanonicalFactModality::Hypothetical,
        attribution: None,
    }).expect("hypothetical date remains typed");
    assert_eq!(value.normalized_value, "--04-09");
    assert_eq!(value.assertion_kind, fact_extraction_kit::FactAssertionKind::Hypothesized);
    assert_eq!(value.modality, CanonicalFactModality::Hypothetical);
}
