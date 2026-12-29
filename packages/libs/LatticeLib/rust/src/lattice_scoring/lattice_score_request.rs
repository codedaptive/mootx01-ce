// lattice_scoring/lattice_score_request.rs — LatticeScoreRequest, the input to a scorer.

use super::LatticeLabelCatalog;

#[derive(Debug, Clone)]
pub struct LatticeScoreRequest {
    pub source_revision: String,
    pub text: String,
    pub current_code: String,
    pub catalog: LatticeLabelCatalog,
    pub keep: usize,
    pub work_budget: usize,
}
