// emit_engine_metric.rs: the CorpusKit-tagged counter the per-signal float
// lane emits for each outcome.

use intellectus_lib::{report, StatSample};

/// Emit one CorpusKit-tagged counter (the same shape the corpus/float_lane/ files use).
pub(super) fn emit_engine_metric(name: &str, value: f64) {
    report!(StatSample::metric(
        name.to_string(),
        value,
        [("kit".to_string(), "CorpusKit".to_string())]
            .into_iter()
            .collect(),
        {
            use std::time::{SystemTime, UNIX_EPOCH};
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0)
        },
    ));
}
