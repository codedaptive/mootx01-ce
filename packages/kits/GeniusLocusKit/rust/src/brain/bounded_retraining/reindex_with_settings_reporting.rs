// brain/bounded_retraining/reindex_with_settings_reporting.rs — the LSA
// retrain under the backstops, with progress reports.

use corpus_kit::CorpusContentEngine;
use corpus_kit::error::CorpusKitError;

use super::{backstop_budget, reindex_with_budget_reporting};

/// `reindex_with_settings` with a progress callback (one report when
/// training starts, one per re-embed batch, one before publish). The
/// coordinator records each report for `moot_rebuild_status` and hands it
/// to the host's observer.
pub fn reindex_with_settings_reporting(
    engine: &CorpusContentEngine,
    now: i64,
    progress: &dyn Fn(&corpus_kit::CorpusRetrainingProgress),
) -> Result<bool, CorpusKitError> {
    reindex_with_budget_reporting(engine, now, &backstop_budget(), progress)
}
