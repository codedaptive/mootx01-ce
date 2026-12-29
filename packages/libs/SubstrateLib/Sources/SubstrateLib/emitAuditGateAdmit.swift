// emitAuditGateAdmit.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.audit_gate.admit_count` for a successful admit.
///
/// No production code calls this helper, so `AuditGate.admit` does not emit
/// the metric. Any call site must run after `AuditGate.admit` returns `.success`.
/// The `nounType` raw value is included as a tag so callers can break down
/// admit traffic by noun type.
///
/// Off-path guarantee: when `Intellectus.isEnabled` is false this
/// function returns after a single atomic load with no allocation.
///
/// - Parameters:
///   - nounTypeRaw: `NounType.rawValue` as a String for the tag
///   - ts:          epoch seconds (caller-supplied — never read a clock here)
@inline(__always)
func emitAuditGateAdmit(nounTypeRaw: String, ts: Double) {
    // Disabled path: single atomic load + branch; no metric constructed.
    Intellectus.report(.metric(
        name: SubstrateLibMetric.auditGateAdmitCount,
        value: 1.0,
        tags: ["noun_type": nounTypeRaw],
        ts: ts
    ))
}
