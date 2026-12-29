// lattice_scoring/lattice_score_request_impl.rs — LatticeScoreRequest's constructor.

use super::{LatticeLabelCatalog, LatticeScoreRequest};

impl LatticeScoreRequest {
    pub fn new(source_revision: &str, text: &str, current_code: &str,
               catalog: LatticeLabelCatalog, keep: usize, work_budget: usize) -> Self {
        Self { source_revision: source_revision.into(), text: text.into(), current_code: current_code.into(),
            catalog, keep, work_budget }
    }
}
