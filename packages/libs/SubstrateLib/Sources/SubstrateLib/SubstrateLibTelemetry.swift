// SubstrateLibTelemetry.swift
//
// Self-report telemetry emission helpers for SubstrateLib.
//
// SubstrateLib is the determinism floor of the substrate stack — it
// must never read a clock, introduce non-determinism, or change the
// functional output of any verb based on monitoring state. The emit
// helpers (one `emit*.swift` file each) satisfy those invariants:
//
//   1. Every emit is wrapped in `Intellectus.report(...)`, which is a
//      single `Atomic<Bool>.load(.acquiring) + branch` when monitoring
//      is disabled (the default). No metric is constructed, no lock
//      is acquired, and no allocation occurs on the off-path. The
//      substrate's functional behavior is byte-identical whether
//      monitoring is on or off.
//
//   2. Timestamps are caller-supplied (`ts` parameter as epoch seconds
//      Double). No clock is ever read inside this file or inside any
//      SubstrateLib source. The caller stamps once at the verb boundary
//      and passes the value down; the verb helpers pass it to the emit
//      functions.
//
//   3. Counts and outcomes are derived from values already computed
//      by the verb path — no extra work is done on the off-path.
//
// Metric shapes (exact names and tag keys are fixed). "wired" means a
// production path calls the emit helper; "helper defined" means none does.
//
//   substratelib.audit_gate.admit_count — helper defined; no production caller
//     kind: metric, value: 1.0 per successful admit a caller reports; admit does not emit it
//     tags: ["noun_type": "<raw>"], ts: epoch seconds
//
//   substratelib.audit_gate.reject_count — helper defined; no production caller
//     kind: metric, value: 1.0 per rejected admit a caller reports; admit does not emit it
//     tags: ["violation": "<violation-name>"], ts: epoch seconds
//
//   substratelib.verb.capture_count (wired)
//     kind: metric, value: 1.0 per successful Substrate.capture
//     tags: ["noun_type": "<raw>"], ts: epoch seconds
//
//   substratelib.verb.mutate_count (wired)
//     kind: metric, value: 1.0 per successful Substrate.mutate
//     tags: ["mutation_kind": "<token>"], ts: epoch seconds
//
//   substratelib.verb.withdraw_count (wired)
//     kind: metric, value: 1.0 per successful Substrate.withdraw
//     tags: [:], ts: epoch seconds
//
//   substratelib.verb.expunge_count (wired)
//     kind: metric, value: 1.0 per successful Substrate.expunge
//     tags: [:], ts: epoch seconds
//
//   substratelib.verb.recall_count (wired)
//     kind: metric, value: 1.0 per Substrate.recall call
//     tags: ["result_count": "<n>"], ts: epoch seconds
//
//   substratelib.verb.reanchor_count (wired)
//     kind: metric, value: 1.0 per successful Substrate.reanchor
//     tags: [:], ts: epoch seconds
//
//   substratelib.write_gate.admitted_count — helper defined; no production caller
//     kind: metric, value: 1.0 per successful admit a caller reports; admit does not emit it
//     tags: ["verb": "<verb>"], ts: epoch seconds
//
//   substratelib.write_gate.rejected_count — helper defined; no production caller
//     kind: metric, value: 1.0 per rejected admit a caller reports; admit does not emit it
//     tags: ["verb": "<verb>", "reason": "<reason>"], ts: epoch seconds


// MARK: - Metric name constants

/// Metric name constants for the `substratelib.*` namespace.
///
/// All emission points reference these constants rather than inline
/// string literals, so the complete metric catalogue is discoverable
/// in one place and typos are caught at compile time.
enum SubstrateLibMetric {

    // MARK: AuditGate metrics

    /// Metric name for a successful `AuditGate.admit`. Its emit helper,
    /// `emitAuditGateAdmit`, has no production caller, so `admit` does not emit it.
    static let auditGateAdmitCount = "substratelib.audit_gate.admit_count"

    /// Metric name for a rejected `AuditGate.admit` (GateViolation). Its emit
    /// helper, `emitAuditGateReject`, has no production caller, so `admit` does not emit it.
    static let auditGateRejectCount = "substratelib.audit_gate.reject_count"

    // MARK: Verb activity metrics

    /// Incremented once per successful `Substrate.capture`.
    static let verbCaptureCount = "substratelib.verb.capture_count"

    /// Incremented once per successful `Substrate.mutate`.
    static let verbMutateCount = "substratelib.verb.mutate_count"

    /// Incremented once per successful `Substrate.withdraw`.
    static let verbWithdrawCount = "substratelib.verb.withdraw_count"

    /// Incremented once per successful `Substrate.expunge`.
    static let verbExpungeCount = "substratelib.verb.expunge_count"

    /// Incremented once per `Substrate.recall` call.
    static let verbRecallCount = "substratelib.verb.recall_count"

    /// Incremented once per successful `Substrate.reanchor`.
    static let verbReanchorCount = "substratelib.verb.reanchor_count"

    // MARK: Write-gate decision metrics

    /// Metric name for an admitted write. Its emit helper,
    /// `emitWriteGateAdmitted`, has no production caller, so `admit` does not emit it.
    static let writeGateAdmittedCount = "substratelib.write_gate.admitted_count"

    /// Metric name for a rejected write. Its emit helper, `emitWriteGateRejected`,
    /// has no production caller, so `admit` does not emit it.
    static let writeGateRejectedCount = "substratelib.write_gate.rejected_count"
}
