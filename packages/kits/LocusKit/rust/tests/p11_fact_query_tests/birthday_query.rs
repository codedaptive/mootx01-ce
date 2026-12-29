// codechi:test zit
//! A positive birthday query keeps partial dates, evidence and separate coverage.
//! `FixedCoverage` and its resolver impl are this file's own fake, so they stay here, not in support.rs.

use std::collections::BTreeSet;
use locus_kit::fact_query::FactCoverage;
use locus_kit::fact_query::FactCoverageResolver;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceState;

use super::support::*;

struct FixedCoverage(FactCoverage);
impl FactCoverageResolver for FixedCoverage {
    fn resolve(&self, _query: &FactQuery) -> Result<FactCoverage, String> { Ok(self.0.clone()) }
}

#[test]
fn positive_birthday_query_keeps_partial_dates_evidence_and_separate_coverage() {
    let seeded = seeded();
    let query = make_query(&["birthday_on"], Some("birthday"), &[FactSourceState::Current],
        &["asserted"], &["positive"], &["factual", "quoted"], 16);
    let coverage = FixedCoverage(FactCoverage { eligible_sources: 13, completed_with_facts: 7,
        completed_empty: 1, filtered_negative: 0, partial: 1, rejected: 1, failed: 1,
        unsupported: 1, deferred: 1, legacy_unknown: 0, complete: false });
    let page = seeded.estate.query_facts(&query, Some(&coverage)).expect("public birthday query");
    let values: BTreeSet<_> = page.facts.iter().map(|r| r.canonical_value.normalized_value.as_str()).collect();
    assert_eq!(values, BTreeSet::from(["--03-14", "--06-20", "--07-04", "2026-02"]));
    assert_eq!(page.facts.iter().find(|r| r.canonical_value.normalized_value == "2026-02")
        .unwrap().canonical_value.temporal_precision.as_deref(), Some("month"));
    assert!(page.facts.iter().all(|r| r.canonical_value.polarity == "positive"
        && r.source.current_state == FactSourceState::Current && r.source.evidence_available));
    let attributed = page.facts.iter().find(|r| r.fact.subject == "Bob").unwrap();
    assert_eq!(attributed.canonical_value.attribution.as_deref(), Some("Alice"));
    assert_eq!(attributed.canonical_value.modality, "quoted");
    assert_eq!(attributed.fact.evidence_quote, "Alice said, \"Bob's birthday is July 4.\"");
    let zoe = page.facts.iter().find(|r| r.fact.subject == "Zoë").unwrap();
    assert_eq!(zoe.fact.evidence_end, zoe.fact.evidence_quote.chars().count() as i64);
    assert_eq!(zoe.fact.evidence_end_utf8_byte, zoe.fact.evidence_quote.len() as i64);
    assert_eq!(page.coverage, coverage.0, "coverage describes extraction work, not page count");
    assert!(page.enumeration_complete);
}
