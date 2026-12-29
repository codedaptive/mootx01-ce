use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.withdraw_count` after a successful withdraw.
///
/// # Parameters
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_withdraw_count(ts: f64) {
    report!(StatSample::metric(
        metric::VERB_WITHDRAW_COUNT.into(),
        1.0,
        Default::default(),
        ts,
    ));
}
