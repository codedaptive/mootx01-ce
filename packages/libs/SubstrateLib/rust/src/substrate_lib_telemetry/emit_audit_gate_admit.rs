use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.audit_gate.admit_count` for a successful admit.
/// No production code calls this helper, so `AuditGate::admit` does not emit it.
///
/// Off-path cost when monitoring is disabled: one `AtomicBool::load(Acquire)`
/// + branch; `StatSample` is never constructed.
///
/// # Parameters
/// - `noun_type_raw`: The NounType ordinal as a string, for the `noun_type` tag.
/// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
#[inline(always)]
pub fn emit_audit_gate_admit(noun_type_raw: &str, ts: f64) {
    report!(StatSample::metric(
        metric::AUDIT_GATE_ADMIT_COUNT.into(),
        1.0,
        [("noun_type".to_string(), noun_type_raw.to_string())].into(),
        ts,
    ));
}
