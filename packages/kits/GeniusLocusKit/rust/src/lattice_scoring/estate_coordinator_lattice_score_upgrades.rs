use super::LatticeScoreScope;
use crate::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
use crate::preferred_worker::ProviderUpgradeTicket;
use crate::EstateCoordinator;
use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;
use std::collections::BTreeMap;

impl EstateCoordinator {
    pub(super) fn lattice_score_upgrades(&self, scope: &LatticeScoreScope<'_>, estate: &Estate, limit: usize)
        -> Result<(BTreeMap<String, ProviderUpgradeTicket>, Vec<Drawer>), String> {
        let mut upgrades = BTreeMap::new();
        let mut sources = Vec::new();
        for ticket in self.prepare_provider_upgrade_batch(scope.handle, A::TASK_ID, limit, scope.now_millis)? {
            let Some(source) = estate.get_drawer(&ticket.work_key.source_revision.source_id).map_err(|e| e.to_string())? else { continue };
            if A::work_key(A::source_revision(&scope.estate_id, &source), scope.policy) != ticket.work_key { continue }
            upgrades.insert(source.id.clone(), ticket);
            sources.push(source);
        }
        Ok((upgrades, sources))
    }
}
