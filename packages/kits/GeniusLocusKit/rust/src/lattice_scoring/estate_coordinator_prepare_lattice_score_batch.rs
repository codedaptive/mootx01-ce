use super::lattice_score_policy_valid::lattice_score_policy_valid;
use super::{LatticeScoreBatch, LatticeScoreBatchReport};
use crate::brain::duty_queue::DutyKind;
use crate::lattice_suggestion_adapter::{LatticeScorePolicy, LatticeSuggestionAdapter as A};
use crate::local_execution_eligibility::LocalExecutionRequest;
use crate::{EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

impl EstateCoordinator {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare_lattice_score_batch(&self, handle: &EstateHandle, scorer: &dyn LatticeScorer,
        catalog: &LatticeLabelCatalog, policy: &LatticeScorePolicy, limit: usize, now_millis: i64,
        request: LocalExecutionRequest) -> Result<Option<LatticeScoreBatch>, String> {
        let limit = if request == LocalExecutionRequest::ForegroundSingleSource { limit.min(1) } else { limit };
        if !lattice_score_policy_valid(scorer, catalog, policy, limit) {
            return Err("invalid filing policy".into());
        }
        if !self.feature_preference(handle, A::TASK_ID)?.enabled { return Ok(None); }
        let checkpoints = self.fact_checkpoints(handle).map_err(|e| e.to_string())?;
        let Some(lease) = checkpoints.acquire_drain_lease(&DutyKind::LatticeScore.stream_id())
            .map_err(|e| e.to_string())? else { return Ok(None) };
        self.refresh_lattice_provider_registration(handle, scorer, now_millis)?;
        let scope = self.lattice_score_scope(handle, scorer, catalog, policy, request, now_millis)?;
        let estate = self.estate_for(handle).map_err(|e| e.to_string())?;
        let (upgrades, mut upgrade_sources) = self.lattice_score_upgrades(&scope, estate, limit)?;
        let mut batch = LatticeScoreBatch { items: Vec::new(), report: LatticeScoreBatchReport::default(),
            request, now_millis, _lease: lease };
        let mut worked = 0usize;
        let mut cursor: Option<String> = None;
        while batch.report.scanned < 4_096 && worked < limit {
            let upgrade_page = !upgrade_sources.is_empty();
            let page = if upgrade_page { std::mem::take(&mut upgrade_sources) } else {
                estate.active_drawers_after(cursor.as_deref(), (4_096 - batch.report.scanned).min(256)).map_err(|e| e.to_string())? };
            if page.is_empty() { break; }
            if !upgrade_page { cursor = page.last().map(|drawer| drawer.id.clone()); }
            for source in page {
                if worked >= limit { break; }
                batch.report.scanned += 1;
                if upgrades.contains_key(&source.id) && batch.items.iter().any(|item| item.source.id == source.id) { continue; }
                let Some(owed) = self.lattice_score_owed(&scope, &upgrades, source, &mut batch.report)? else { continue };
                worked += 1;
                if let Some(item) = self.admit_lattice_score_source(&scope, &checkpoints, owed, &mut batch.report)? {
                    batch.items.push(item);
                }
            }
        }
        Ok(Some(batch))
    }
}
