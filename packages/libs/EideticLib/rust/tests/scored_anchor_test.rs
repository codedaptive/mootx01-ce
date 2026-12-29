// codechi:test rit
// scored_anchor_test.rs: tests for scored_anchor::scored_anchor. The
// view never alters the anchor, and `agreement` is None when there is no
// scored suggestion.

use eidetic_lib::{scored_anchor::scored_anchor, Anchor};
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog, LatticeScore,
    LatticeScoreCoverage, LatticeScoreDisposition, LatticeScoreKind, LatticeScoreRequest,
    LatticeScoreResult};

fn score_result(disposition: LatticeScoreDisposition) -> LatticeScoreResult {
    LatticeScoreResult {
        source_revision: "revision".into(),
        package_id: "package".into(),
        provider_recipe_id: "filing".into(),
        catalog_id: "catalog".into(),
        policy_profile_id: "policy".into(),
        scores: vec![LatticeScore::new("500", 0.9, LatticeScoreKind::Sigmoid)],
        coverage: LatticeScoreCoverage {
            requested_labels: 1,
            covered_label_ids: vec!["fdc:500".into()],
            input_truncated: false,
        },
        disposition,
    }
}

#[test]
fn scored_anchor_agreement_is_true_when_codes_match() {
    let anchor = Anchor { code: "500".into(), wikidata_qid: Some("Q2329".into()), confidence: 32, data_version: "fixture".into() };
    let suggestion = score_result(LatticeScoreDisposition::Scored);
    let view = scored_anchor(anchor.clone(), Some(suggestion.clone()));
    assert_eq!(view.agreement, Some(true));
    assert_eq!(view.suggested_code.as_deref(), Some("500"));
    assert_eq!(view.anchor, anchor);
    assert_eq!(view.disposition, Some(LatticeScoreDisposition::Scored));
    assert_eq!(view.suggestion, Some(suggestion));
}

#[test]
fn non_scored_dispositions_carry_no_suggested_code() {
    let anchor = Anchor { code: "500".into(), wikidata_qid: Some("Q2329".into()), confidence: 32, data_version: "fixture".into() };
    for disposition in [LatticeScoreDisposition::Abstained, LatticeScoreDisposition::Partial, LatticeScoreDisposition::Unsupported] {
        let suggestion = score_result(disposition);
        let view = scored_anchor(anchor.clone(), Some(suggestion.clone()));
        assert_eq!(view.suggested_code, None, "{disposition:?}");
        assert_eq!(view.agreement, None, "{disposition:?}");
        assert_eq!(view.disposition, Some(disposition));
        assert_eq!(view.suggestion, Some(suggestion));
        assert_eq!(view.anchor, anchor);
    }
}

#[test]
fn scored_anchor_is_pure_and_unscored_is_not_disagreement() {
    let anchor = Anchor { code: "500".into(), wikidata_qid: None, confidence: 32, data_version: "1".into() };
    let empty = scored_anchor(anchor.clone(), None);
    assert_eq!(empty.anchor, anchor);
    assert_eq!(empty.agreement, None);
    let catalog = LatticeLabelCatalog::new("catalog", &"a".repeat(64), "en", 1, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
        LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()]),
    ]);
    let request = LatticeScoreRequest::new("revision", "text", "500", catalog, 2, 2);
    let result = LatticeScoreResult::validate(&request, "package", "filing", "qualified-filing", vec![
        LatticeScore::new("600", 0.9, LatticeScoreKind::Sigmoid),
        LatticeScore::new("500", 0.2, LatticeScoreKind::Sigmoid),
    ], vec!["fdc:500".into(), "fdc:600".into()], false);
    let view = scored_anchor(anchor.clone(), Some(result));
    assert_eq!(view.anchor, anchor);
    assert_eq!(view.agreement, Some(false));
    assert_eq!(view.suggested_code.as_deref(), Some("600"));
}
