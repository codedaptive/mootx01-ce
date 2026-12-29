// emitVerbWithdrawCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.withdraw_count` after a successful withdraw.
///
/// - Parameters:
///   - ts: epoch seconds (caller-supplied)
@inline(__always)
func emitVerbWithdrawCount(ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbWithdrawCount,
        value: 1.0,
        tags: [:],
        ts: ts
    ))
}
