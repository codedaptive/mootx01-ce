// emitAuditGateReject.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.audit_gate.reject_count` for a gate violation.
///
/// No production code calls this helper, so `AuditGate.admit` does not emit
/// the metric. Any call site must run after `AuditGate.admit` returns `.failure`.
/// The violation name is included as a tag so operators can distinguish
/// vocabulary errors from transition errors.
///
/// - Parameters:
///   - violationName: short name for the `GateViolation` case
///   - ts:            epoch seconds (caller-supplied)
@inline(__always)
func emitAuditGateReject(violationName: String, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.auditGateRejectCount,
        value: 1.0,
        tags: ["violation": violationName],
        ts: ts
    ))
}
