// emitVerbReanchorCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.reanchor_count` after a successful reanchor.
///
/// - Parameters:
///   - ts: epoch seconds (caller-supplied)
@inline(__always)
func emitVerbReanchorCount(ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbReanchorCount,
        value: 1.0,
        tags: [:],
        ts: ts
    ))
}
