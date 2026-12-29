/// Metric name for a successful admit. No production caller; `AuditGate::admit` does not emit it.
pub const AUDIT_GATE_ADMIT_COUNT: &str = "substratelib.audit_gate.admit_count";
/// Metric name for a rejected admit. No production caller; `AuditGate::admit` does not emit it.
pub const AUDIT_GATE_REJECT_COUNT: &str = "substratelib.audit_gate.reject_count";
/// Incremented once per successful `Substrate::capture`.
pub const VERB_CAPTURE_COUNT: &str = "substratelib.verb.capture_count";
/// Incremented once per successful `Substrate::mutate`.
pub const VERB_MUTATE_COUNT: &str = "substratelib.verb.mutate_count";
/// Incremented once per successful `Substrate::withdraw`.
pub const VERB_WITHDRAW_COUNT: &str = "substratelib.verb.withdraw_count";
/// Incremented once per successful `Substrate::expunge`.
pub const VERB_EXPUNGE_COUNT: &str = "substratelib.verb.expunge_count";
/// Incremented once per `Substrate::recall` call.
pub const VERB_RECALL_COUNT: &str = "substratelib.verb.recall_count";
/// Incremented once per successful `Substrate::reanchor`.
pub const VERB_REANCHOR_COUNT: &str = "substratelib.verb.reanchor_count";
/// Metric name for an admitted write. No production caller; `AuditGate::admit` does not emit it.
pub const WRITE_GATE_ADMITTED_COUNT: &str = "substratelib.write_gate.admitted_count";
/// Metric name for a rejected write. No production caller; `AuditGate::admit` does not emit it.
pub const WRITE_GATE_REJECTED_COUNT: &str = "substratelib.write_gate.rejected_count";
