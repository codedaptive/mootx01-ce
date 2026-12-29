// codechi:test zit
//! Assertion and history queries keep negative, hypothetical and superseded meaning.

use std::collections::BTreeSet;
use locus_kit::fact_query::FactCoverage;
use locus_kit::fact_query::FactQuery;
use locus_kit::fact_query::FactSourceScope;
use locus_kit::fact_query::FactSourceState;

use super::support::*;

#[test]
fn assertion_and_history_queries_preserve_negative_hypothetical_and_superseded_meaning() {
    let seeded = seeded();
    let negative_query = make_query(&["birthday_on"], Some("birthday"), &[FactSourceState::Current],
        &["asserted"], &["negative"], &["factual"], 10);
    let negative = seeded.estate.query_facts(&negative_query, None).unwrap();
    assert_eq!(negative.facts.iter().map(|r| r.canonical_value.normalized_value.as_str()).collect::<Vec<_>>(),
        vec!["1988-05-02"]);
    assert_eq!(negative.facts[0].canonical_value.polarity, "negative");
    let hypothetical_query = make_query(&["birthday_on"], Some("birthday"), &[FactSourceState::Current],
        &["hypothesized"], &["positive"], &["hypothetical"], 10);
    let hypothetical = seeded.estate.query_facts(&hypothetical_query, None).unwrap();
    assert_eq!(hypothetical.facts[0].canonical_value.normalized_value, "--04-09");
    assert_eq!(hypothetical.facts[0].canonical_value.modality, "hypothetical");

    let history_query = make_query(&["works_at", "has_role"], Some("work"),
        &[FactSourceState::Current, FactSourceState::Superseded], &["asserted"], &["positive"], &["factual"], 10);
    let history = seeded.estate.query_facts(&history_query, None).unwrap();
    let employment: BTreeSet<_> = history.facts.iter()
        .map(|r| format!("{}={}", r.fact.predicate, r.fact.object)).collect();
    assert_eq!(employment, BTreeSet::from(["works_at=Acme".into(), "has_role=designer".into(),
        "works_at=Northstar".into(), "has_role=researcher".into()]));
    assert!(history.facts.iter().all(|r| r.fact.predicate == "works_at" || r.fact.predicate == "has_role"));
    let old = history.facts.iter().find(|r| r.fact.object == "Northstar").unwrap();
    assert_eq!(old.source.current_state, FactSourceState::Superseded);
    assert_eq!(old.source.visible_successor_ids, vec![seeded.sources["work-current"].clone()]);
    let old_only = FactQuery { scope: FactSourceScope::SourceIDs(vec![old.source.source_id.clone()]),
        ..history_query.clone() };
    let scoped = seeded.estate.query_facts(&old_only, None).unwrap();
    assert_eq!(scoped.facts.len(), 2);
    assert!(scoped.facts.iter().all(|r| r.source.visible_successor_ids.is_empty()),
        "a denied successor ID is absent from historical context");
    let current_query = FactQuery { source_states: [FactSourceState::Current].into_iter().collect(), ..history_query };
    let current = seeded.estate.query_facts(&current_query, None).unwrap();
    let current_employment: BTreeSet<_> = current.facts.iter()
        .map(|r| format!("{}={}", r.fact.predicate, r.fact.object)).collect();
    assert_eq!(current_employment, BTreeSet::from(["works_at=Acme".into(), "has_role=designer".into()]));
    assert_eq!(current.coverage, FactCoverage::unavailable(),
        "missing extraction coverage remains legacy-unknown, not completed-empty");
}
