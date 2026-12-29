// brain/bounded_retraining/reindex_with_budget_reporting.rs — the LSA
// retrain under a caller's budget.

use corpus_kit::{CorpusContentEngine, RetrainingBudget};
use corpus_kit::error::CorpusKitError;

/// `reindex_with_settings_reporting` under `budget` instead of the backstops:
/// `Ok(false)` when `budget` was reached and the serving basis was kept.
pub fn reindex_with_budget_reporting(
    engine: &CorpusContentEngine,
    now: i64,
    budget: &RetrainingBudget,
    progress: &dyn Fn(&corpus_kit::CorpusRetrainingProgress),
) -> Result<bool, CorpusKitError> {
    let report = engine.reindex_with_budget_reporting(now, budget, progress)?;
    if !report.skipped_model_ids.is_empty() {
        eprintln!("mootx01 reindex: LSA retraining DEGRADED, a backstop was reached and the serving basis was kept: {:?}", report.skipped_model_ids);
        return Ok(false);
    }
    Ok(true)
}
