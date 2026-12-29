// brain/bounded_retraining/reindex_with_settings.rs — the LSA retrain under
// the backstops, without progress reports.

use corpus_kit::CorpusContentEngine;
use corpus_kit::error::CorpusKitError;

use super::reindex_with_settings_reporting;

/// Returns `Ok(true)` for a full retrain and `Ok(false)` when a backstop
/// was reached and the serving basis was kept (DEGRADED). The caller MUST
/// treat `Ok(false)` the same as an error for vocabulary-baseline purposes:
/// do NOT advance `last_reindex_vocab`, so the next ALPHA or THETA cycle
/// retries instead of accepting a stale basis as current.
pub fn reindex_with_settings(engine: &CorpusContentEngine, now: i64) -> Result<bool, CorpusKitError> {
    reindex_with_settings_reporting(engine, now, &|_| {})
}
