// emitWriteGateAdmitted.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.write_gate.admitted_count` for an admitted write.
/// No production code calls this helper, so `AuditGate.admit` does not emit it.
///
/// - Parameters:
///   - verb: the verb string passed to the admit call
///   - ts:   epoch seconds (caller-supplied)
@inline(__always)
func emitWriteGateAdmitted(verb: String, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.writeGateAdmittedCount,
        value: 1.0,
        tags: ["verb": verb],
        ts: ts
    ))
}
