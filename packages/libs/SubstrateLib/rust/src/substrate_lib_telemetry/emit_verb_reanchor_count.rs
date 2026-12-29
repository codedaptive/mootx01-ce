use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.reanchor_count` after a successful reanchor.
///
/// # Parameters
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_reanchor_count(ts: f64) {
    report!(StatSample::metric(
        metric::VERB_REANCHOR_COUNT.into(),
        1.0,
        Default::default(),
        ts,
    ));
}
