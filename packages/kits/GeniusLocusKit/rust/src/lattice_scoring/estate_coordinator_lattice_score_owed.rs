use super::derivation_checks::{accepted_standing, equals, AcceptedStanding};
use super::{LatticeScoreBatchReport, LatticeScoreOwed, LatticeScoreScope};
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use crate::preferred_worker::ProviderUpgradeTicket;
use crate::EstateCoordinator;
use locus_kit::drawer::Drawer;
use persistence_kit::TypedValue;
use std::collections::BTreeMap;

impl EstateCoordinator {
    pub(super) fn lattice_score_owed(&self, scope: &LatticeScoreScope<'_>, upgrades: &BTreeMap<String, ProviderUpgradeTicket>,
        source: Drawer, report: &mut LatticeScoreBatchReport) -> Result<Option<LatticeScoreOwed>, String> {
        if !A::eligible(source.adjective_bitmap, source.tombstoned_at.is_some()) || source.content.is_empty() {
            report.deferred += 1;
            return Ok(None);
        }
        let revision = A::source_revision(&scope.estate_id, &source);
        let work = A::work_key(revision.clone(), scope.policy);
        if !work.identifiers_are_ascii() {
            report.deferred += 1;
            return Ok(None);
        }
        let upgrade = upgrades.get(&source.id).cloned();
        let upgrade_context = upgrade.as_ref().map(|ticket| self.provider_upgrade_context(scope.handle, ticket)).transpose()?.flatten();
        if upgrade.is_some() && upgrade_context.is_none() {
            return Ok(None);
        }
        let replacing = match accepted_standing(&scope.derivations, &work, &source, scope.catalog, scope.policy)? {
            AcceptedStanding::Invalid(id) => Some(id),
            AcceptedStanding::Readable if upgrade.is_none() => return Ok(None),
            AcceptedStanding::Readable | AcceptedStanding::Absent => None,
        };
        let digest = work.digest().map_err(|e| e.to_string())?;
        let prior = scope.storage.row_store().query("derivation_results",
            Some(&equals("derivation_results", "work_key_digest", &digest)), &[], None, None)
            .map_err(|e| e.to_string())?;
        if upgrade.is_none() && prior.iter().any(|row| matches!(row.get("outcome"),
            Some(TypedValue::Text(value)) if value == "filtered_negative" || value == "unsupported")) {
            return Ok(None);
        }
        Ok(Some(LatticeScoreOwed { source, revision, work, upgrade, upgrade_context, replacing }))
    }
}
