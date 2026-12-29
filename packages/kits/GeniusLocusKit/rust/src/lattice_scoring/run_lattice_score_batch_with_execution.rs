use super::run_lattice_score::run_lattice_score;
use super::LatticeScoreBatchReport;
use crate::brain::foreground_gate::ForegroundGate;
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use crate::local_execution_eligibility::LocalExecutionRequest;
use crate::{EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

impl EstateCoordinator {
    #[allow(clippy::too_many_arguments)]
    pub fn run_lattice_score_batch_with_execution(&self, handle: &EstateHandle, scorer: &dyn LatticeScorer,
        catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy, limit: usize, now_millis: i64,
        request: LocalExecutionRequest) -> Result<LatticeScoreBatchReport, String> {
        let Some(batch) = self.prepare_lattice_score_batch(handle, scorer, catalog, policy, limit, now_millis, request)? else {
            return Ok(LatticeScoreBatchReport::default());
        };
        let gate = match request {
            LocalExecutionRequest::BackgroundBatch => self.foreground_gate.clone(),
            LocalExecutionRequest::ForegroundSingleSource => ForegroundGate::default(),
        };
        let scored = run_lattice_score(&batch, scorer, &gate);
        self.commit_lattice_score(handle, batch, scored, scorer, catalog, policy)
    }
}
