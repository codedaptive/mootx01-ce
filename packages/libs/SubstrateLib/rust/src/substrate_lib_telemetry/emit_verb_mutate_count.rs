use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.mutate_count` after a successful mutate.
///
/// # Parameters
/// - `mutation_kind_token`: The mutation kind token string.
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_mutate_count(mutation_kind_token: &str, ts: f64) {
    report!(StatSample::metric(
        metric::VERB_MUTATE_COUNT.into(),
        1.0,
        [("mutation_kind".to_string(), mutation_kind_token.to_string())].into(),
        ts,
    ));
}
