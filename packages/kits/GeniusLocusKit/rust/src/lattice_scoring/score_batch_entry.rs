use super::LatticeScoreBatchReport;
use crate::{EstateCoordinator, EstateHandle};
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use crate::local_execution_eligibility::LocalExecutionRequest;
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

impl EstateCoordinator {
    pub fn lattice_score_owed_count(&self, handle: &EstateHandle) -> Result<usize, String> {
        Ok(self.lattice_score_owed_count_until(handle, &|| true)?.unwrap_or_default())
    }

    pub fn run_lattice_score_batch(&self, handle: &EstateHandle, scorer: &dyn LatticeScorer,
        catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy, limit: usize,
        now_millis: i64) -> Result<LatticeScoreBatchReport, String> {
        self.run_lattice_score_batch_with_execution(handle,scorer,catalog,policy,limit,now_millis,LocalExecutionRequest::BackgroundBatch)
    }
}
