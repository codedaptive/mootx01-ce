// codechi:test rit
use super::*;
use crate::lattice_scoring::LatticeScorerActivation;
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::LatticeLabelCatalog;

#[test]
fn open_check_registry_review_active_lattice_scores() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    let result = kit.review_active_lattice_scores(&handle, &["source".into()]);
    assert_eq!(result.err(), Some(LatticeVerbError::EstateNotOpen { estate_uuid: handle.estate_uuid }));
}

#[test]
fn apply_active_lattice_scores_rejects_blank_actor() {
    let (mut kit, handle) = open_one();
    let catalog = LatticeLabelCatalog::new("fixture", &"a".repeat(64), "en", 1, vec![]);
    let policy = LatticeScorePolicy { catalog_id: "fixture".into(), policy_revision: "1".into(),
        quality_ranks: [("quality".into(), 1)].into(),
        minimum_score_by_profile: [("quality".into(), 0.5)].into() };
    kit.activate_lattice_scorer(&handle, LatticeScorerActivation {
        scorer: Arc::new(support::WindowScorer), catalog, policy,
    }).unwrap();
    let result = kit.apply_active_lattice_scores(&handle, &[], "  ", 1);
    assert_eq!(result.err(), Some(LatticeVerbError::InvalidPolicy));
}
