use std::{path::Path, sync::Arc};
use genius_locus_kit::lattice_scoring::{LatticeScorerActivation};
use genius_locus_kit::lattice_suggestion_adapter::LatticeScorePolicy;
use genius_locus_kit::runtime_lattice_scorer::RuntimeLatticeScorer;

pub(crate) fn build_with(directory: &Path, manager: impl FnOnce() -> Arc<model_runtime_kit::ModelRuntimeManager>)
    -> Option<LatticeScorerActivation> {
    let data = std::fs::read(directory.join("config.json")).ok()?;
    let root: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let filing = root.get("fdc_scoring")?;
    if filing.get("enabled")?.as_bool()? != true { return None; }
    let profile = filing.get("profile_id")?.as_str()?;
    let policy_revision = filing.get("policy_revision")?.as_str()?;
    let threshold = filing.get("minimum_score")?.as_f64()?;
    let rank = filing.get("quality_rank")?.as_i64()?;
    if profile.is_empty() || policy_revision.is_empty() || rank <= 0
        || !threshold.is_finite() || !(0.0..=1.0).contains(&threshold) { return None; }
    let descriptor = crate::classifier_package::classifier_descriptor(directory).ok()?;
    let manager = manager();
    let catalog = lattice_lib::lattice_scoring::label_set(1, "en")?;
    let scorer = RuntimeLatticeScorer::new(manager, descriptor,
        "gliclass-instruct-edge-fdc-filing-v1", "fdc-filing-labels-v1", profile,
        &uuid::Uuid::new_v4().to_string(), 14);
    Some(LatticeScorerActivation {
        scorer: Arc::new(scorer),
        policy: LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(),
            policy_revision: policy_revision.into(),
            quality_ranks: [(profile.to_owned(), rank)].into(),
            minimum_score_by_profile: [(profile.to_owned(), threshold)].into() },
        catalog,
    })
}
