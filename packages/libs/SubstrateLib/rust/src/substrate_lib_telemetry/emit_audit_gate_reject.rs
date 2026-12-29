use intellectus_lib::{StatSample, report};

use super::metric;

/// Emit `substratelib.audit_gate.reject_count` for a gate violation.
/// No production code calls this helper, so `AuditGate::admit` does not emit it.
///
/// # Parameters
/// - `violation_name`: Short name for the `GateViolation` case.
/// - `ts`: Caller-supplied epoch seconds.
#[inline(always)]
pub fn emit_audit_gate_reject(violation_name: &str, ts: f64) {
    report!(StatSample::metric(
        metric::AUDIT_GATE_REJECT_COUNT.into(),
        1.0,
        [("violation".to_string(), violation_name.to_string())].into(),
        ts,
    ));
}
