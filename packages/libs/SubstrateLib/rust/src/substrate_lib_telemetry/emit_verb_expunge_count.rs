use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.expunge_count` after a successful expunge.
///
/// # Parameters
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_expunge_count(ts: f64) {
    report!(StatSample::metric(
        metric::VERB_EXPUNGE_COUNT.into(),
        1.0,
        Default::default(),
        ts,
    ));
}
