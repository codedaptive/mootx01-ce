use super::{LatticeScoreBatchReport, LatticeScoreItem, LatticeScoreOwed, LatticeScoreScope};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use crate::preferred_worker::WorkerExecution;
use crate::EstateCoordinator;
use lattice_lib::lattice_scoring::LatticeScoreRequest;
use queuekit::QueueCheckpointStore;

impl EstateCoordinator {
    pub(super) fn admit_lattice_score_source(&self, scope: &LatticeScoreScope<'_>, checkpoints: &QueueCheckpointStore,
        owed: LatticeScoreOwed, report: &mut LatticeScoreBatchReport) -> Result<Option<LatticeScoreItem>, String> {
        let LatticeScoreOwed { source, revision, work, upgrade, upgrade_context, replacing } = owed;
        if !self.feature_preference(scope.handle, A::TASK_ID)?.enabled {
            report.deferred += 1;
            return Ok(None);
        }
        let first_owed_at = match &upgrade {
            Some(ticket) => ticket.first_owed_at,
            None => self.worker_first_owed_at(&work, checkpoints, scope.now_millis)?,
        };
        let coordination = if upgrade.is_some() { upgrade_context } else { self.preferred_worker_context(scope.handle, A::TASK_ID)? };
        if let Some(context) = &coordination {
            if context.configuration.language != scope.catalog.language {
                report.deferred += 1;
                return Ok(None);
            }
            let decision = context.admit_with_execution(&work, &[A::SHAPE_ID.to_string()].into(), first_owed_at, scope.now_millis,
                Some((scope.scorer.package_id(), scope.scorer.provider_recipe_id())), scope.request)?;
            if decision.execution != WorkerExecution::Local {
                if decision.execution == WorkerExecution::WaitingResource {
                    report.waiting_resource += 1;
                    report.waiting_resource_reason = Some(decision.reason.into());
                }
                report.deferred += 1;
                return Ok(None);
            }
        }
        let revision_digest = revision.digest().map_err(|e| e.to_string())?;
        let score_request = LatticeScoreRequest::new(&revision_digest, &source.content, &source.udc_code,
            scope.catalog.clone(), scope.catalog.labels.len().min(8),
            scope.catalog.labels.len().min(32 * scope.scorer.label_limit()));
        let eligibility = self.local_execution_eligibility(scope.handle, A::TASK_ID, scope.request)
            .map_err(|e| e.to_string())?;
        if !eligibility.runnable() {
            report.waiting_resource += 1;
            report.waiting_resource_reason = Some(eligibility.reason.into());
            report.deferred += 1;
            return Ok(None);
        }
        let device_id = coordination.map_or_else(|| "local".to_string(), |context| context.configuration.local_device_id);
        Ok(Some(LatticeScoreItem { source, revision, work, upgrade, replacing, first_owed_at, device_id, score_request }))
    }
}
