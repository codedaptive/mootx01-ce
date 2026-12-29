use super::{LatticeScoreBatchReport, LatticeScoreScope};
use crate::derivations::WorkKey;
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use crate::preferred_worker::{ProviderUpgradeTicket, WorkerExecution};
use crate::EstateCoordinator;

impl EstateCoordinator {
    pub(super) fn lattice_score_still_local(&self, scope: &LatticeScoreScope<'_>, work: &WorkKey,
        upgrade: Option<&ProviderUpgradeTicket>, first_owed_at: i64, report: &mut LatticeScoreBatchReport) -> Result<bool, String> {
        if !self.feature_preference(scope.handle, A::TASK_ID)?.enabled { return Ok(false); }
        if let Some(current) = self.preferred_worker_context(scope.handle, A::TASK_ID)? {
            let decision = current.status_with_execution(work, &[A::SHAPE_ID.to_string()].into(), first_owed_at,
                scope.now_millis, scope.request)?;
            if decision.execution != WorkerExecution::Local {
                if decision.execution == WorkerExecution::WaitingResource {
                    report.waiting_resource += 1;
                    report.waiting_resource_reason = Some(decision.reason.into());
                }
                return Ok(false);
            }
        }
        match upgrade {
            Some(ticket) => Ok(self.provider_upgrade_context(scope.handle, ticket)?.is_some()),
            None => Ok(true),
        }
    }
}
