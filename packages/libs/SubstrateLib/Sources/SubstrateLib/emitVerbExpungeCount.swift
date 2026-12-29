// emitVerbExpungeCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.expunge_count` after a successful expunge.
///
/// - Parameters:
///   - ts: epoch seconds (caller-supplied)
@inline(__always)
func emitVerbExpungeCount(ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbExpungeCount,
        value: 1.0,
        tags: [:],
        ts: ts
    ))
}
