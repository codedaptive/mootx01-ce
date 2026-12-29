// lattice_scoring/lattice_scorer_activation.rs — LatticeScorerActivation, an estate's active scorer,
// catalog and policy.

use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};
use std::sync::Arc;

#[derive(Clone)]
pub struct LatticeScorerActivation {
    pub scorer: Arc<dyn LatticeScorer>,
    pub catalog: LatticeLabelCatalog,
    pub policy: LatticeScorePolicy,
}
