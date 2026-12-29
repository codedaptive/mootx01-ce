use super::{LatticeScoreBatch, LatticeScoreScored};
use crate::brain::duty_queue::duty_step_may_continue;
use crate::brain::foreground_gate::ForegroundGate;
use lattice_lib::lattice_scoring::LatticeScorer;

pub(crate) fn run_lattice_score(batch: &LatticeScoreBatch, scorer: &dyn LatticeScorer, gate: &ForegroundGate) -> LatticeScoreScored {
    let mut scored = LatticeScoreScored { results: Vec::new(), gave_way: false, error: None };
    for (index, item) in batch.items.iter().enumerate() {
        if !duty_step_may_continue(gate) {
            scored.gave_way = true;
            break;
        }
        let request = &item.score_request;
        match scorer.score(request) {
            Ok(result) if result.source_revision != request.source_revision
                || result.catalog_id != request.catalog.catalog_id
                || result.package_id != scorer.package_id()
                || result.provider_recipe_id != scorer.provider_recipe_id()
                || result.policy_profile_id != scorer.policy_profile_id() => {
                scored.error = Some((index, "mismatched filing result".into()));
                break;
            }
            Ok(result) => scored.results.push(result),
            Err(error) => {
                scored.error = Some((index, error));
                break;
            }
        }
    }
    scored
}
