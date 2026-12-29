use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.verb.capture_count` after a successful capture.
///
/// # Parameters
/// - `noun_type_raw`: NounType ordinal string for the `noun_type` tag.
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_verb_capture_count(noun_type_raw: &str, ts: f64) {
    report!(StatSample::metric(
        metric::VERB_CAPTURE_COUNT.into(),
        1.0,
        [("noun_type".to_string(), noun_type_raw.to_string())].into(),
        ts,
    ));
}
