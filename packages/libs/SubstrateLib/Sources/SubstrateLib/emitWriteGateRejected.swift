// emitWriteGateRejected.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.write_gate.rejected_count` for a rejected write.
/// No production code calls this helper, so `AuditGate.admit` does not emit it.
///
/// - Parameters:
///   - verb:   the verb string passed to the admit call
///   - reason: a short string describing the rejection cause
///   - ts:     epoch seconds (caller-supplied)
@inline(__always)
func emitWriteGateRejected(verb: String, reason: String, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.writeGateRejectedCount,
        value: 1.0,
        tags: ["verb": verb, "reason": reason],
        ts: ts
    ))
}
