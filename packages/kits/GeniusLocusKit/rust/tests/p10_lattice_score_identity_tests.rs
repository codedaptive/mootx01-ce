// codechi:test rit
use genius_locus_kit::derivations::{DerivationOutcome, SourceRevision};
use genius_locus_kit::lattice_suggestion_adapter::{LatticeScorePolicy, LatticeSuggestionAdapter};
use lattice_lib::lattice_scoring::LatticeScoreDisposition;
use std::collections::BTreeMap;

#[test]
fn filing_task_has_independent_work_identity_and_negative_is_not_empty() {
    let revision = SourceRevision::new("estate", "source", "a".repeat(64),
        "fdc:500|parent:room|adjective:0|operational:0");
    let policy = LatticeScorePolicy { catalog_id: "fdc-catalog".into(), policy_revision: "fdc-profile-v1".into(),
        quality_ranks: BTreeMap::from([("qualified-fdc-en".into(), 1)]),
        minimum_score_by_profile: BTreeMap::from([("qualified-fdc-en".into(), 0.8)]) };
    let work = LatticeSuggestionAdapter::work_key(revision, &policy);
    assert_eq!(work.task_id, "lattice-score");
    assert_ne!(work.task_id, "fact-extraction");
    assert_eq!(work.catalog_id, "fdc-catalog");
    assert_eq!(LatticeSuggestionAdapter::outcome(LatticeScoreDisposition::Abstained, false),
        DerivationOutcome::FilteredNegative);
    assert_eq!(LatticeSuggestionAdapter::outcome(LatticeScoreDisposition::Scored, false),
        DerivationOutcome::FilteredNegative);
    assert_eq!(LatticeSuggestionAdapter::outcome(LatticeScoreDisposition::Partial, false),
        DerivationOutcome::Partial);
}
