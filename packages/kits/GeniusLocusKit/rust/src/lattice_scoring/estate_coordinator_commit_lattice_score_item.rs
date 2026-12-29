use super::lattice_score_derivation_result::lattice_score_derivation_result;
use super::write_lattice_score_result::write_lattice_score_result;
use super::{LatticeScoreBatchReport, LatticeScoreItem, LatticeScoreScope};
use crate::derivations::{DerivationDisposition, DerivationOutcome};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use crate::preferred_worker::ProviderUpgradeState;
use crate::EstateCoordinator;
use lattice_lib::lattice_scoring::LatticeScoreResult;

impl EstateCoordinator {
    pub(super) fn commit_lattice_score_item(&self, scope: &LatticeScoreScope<'_>, item: LatticeScoreItem,
        score: LatticeScoreResult, report: &mut LatticeScoreBatchReport) -> Result<(), String> {
        let LatticeScoreItem { source, revision, work, upgrade, replacing, first_owed_at, device_id, .. } = item;
        let outcome = A::outcome(score.disposition, A::valid_score(&score, scope.catalog, scope.policy));
        if !self.lattice_score_still_local(scope, &work, upgrade.as_ref(), first_owed_at, report)? {
            report.deferred += 1;
            return Ok(());
        }
        let (result, bytes) = lattice_score_derivation_result(work, &device_id, &score, outcome, source.content.len(), scope.now_millis)?;
        scope.derivations.stage(&result).map_err(|e| e.to_string())?;
        if outcome != DerivationOutcome::CompleteWithResults {
            if let Some(ticket) = &upgrade {
                self.finish_provider_upgrade(scope.handle, ticket, ProviderUpgradeState::Rejected, scope.now_millis)?;
            }
            if matches!(outcome, DerivationOutcome::FilteredNegative | DerivationOutcome::Unsupported) {
                report.negative += 1;
            } else {
                report.deferred += 1;
            }
            return Ok(());
        }
        let Some(disposition) = write_lattice_score_result(scope, &result, bytes, revision, &source, replacing.as_deref())? else {
            report.deferred += 1;
            return Ok(());
        };
        let accepted = disposition == DerivationDisposition::Accepted;
        if let Some(ticket) = &upgrade {
            self.finish_provider_upgrade(scope.handle, ticket,
                if accepted { ProviderUpgradeState::Accepted } else { ProviderUpgradeState::Rejected }, scope.now_millis)?;
        }
        if accepted { report.scored += 1; } else { report.deferred += 1; }
        Ok(())
    }
}
