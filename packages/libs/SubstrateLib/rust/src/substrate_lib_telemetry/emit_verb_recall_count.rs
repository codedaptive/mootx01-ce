use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.recall_count` after a recall call returns.
///
/// # Parameters
/// - `result_count`: Number of rows returned by the recall.
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_recall_count(result_count: usize, ts: f64) {
    report!(StatSample::metric(
        metric::VERB_RECALL_COUNT.into(),
        1.0,
        [("result_count".to_string(), result_count.to_string())].into(),
        ts,
    ));
}
