use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.write_gate.rejected_count` for a rejected write.
/// No production code calls this helper, so `AuditGate::admit` does not emit it.
///
/// # Parameters
/// - `verb`: The verb string passed to the admit call.
/// - `reason`: A short string describing the rejection cause.
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_write_gate_rejected(verb: &str, reason: &str, ts: f64) {
    report!(StatSample::metric(
        metric::WRITE_GATE_REJECTED_COUNT.into(),
        1.0,
        [
            ("verb".to_string(), verb.to_string()),
            ("reason".to_string(), reason.to_string()),
        ]
        .into(),
        ts,
    ));
}
