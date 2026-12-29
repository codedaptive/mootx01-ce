use super::{LatticeScoreBatch, LatticeScoreBatchReport, LatticeScoreScored};
use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use crate::preferred_worker::ProviderUpgradeState;
use crate::{EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

impl EstateCoordinator {
    pub(crate) fn commit_lattice_score(&self, handle: &EstateHandle, batch: LatticeScoreBatch, scored: LatticeScoreScored,
        scorer: &dyn LatticeScorer, catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy)
        -> Result<LatticeScoreBatchReport, String> {
        let LatticeScoreBatch { items, mut report, request, now_millis, _lease } = batch;
        if let Some((index, error)) = scored.error {
            if let Some(ticket) = items.get(index).and_then(|item| item.upgrade.as_ref()) {
                self.finish_provider_upgrade(handle, ticket, ProviderUpgradeState::Rejected, now_millis)?;
            }
            return Err(error);
        }
        let scope = self.lattice_score_scope(handle, scorer, catalog, policy, request, now_millis)?;
        for (item, score) in items.into_iter().zip(scored.results) {
            self.commit_lattice_score_item(&scope, item, score, &mut report)?;
        }
        Ok(report)
    }
}
