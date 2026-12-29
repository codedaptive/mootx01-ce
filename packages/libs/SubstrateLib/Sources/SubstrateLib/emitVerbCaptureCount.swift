// emitVerbCaptureCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.capture_count` after a successful capture.
///
/// - Parameters:
///   - nounTypeRaw: `NounType.rawValue` as a String for the tag
///   - ts:          epoch seconds (caller-supplied)
@inline(__always)
func emitVerbCaptureCount(nounTypeRaw: String, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbCaptureCount,
        value: 1.0,
        tags: ["noun_type": nounTypeRaw],
        ts: ts
    ))
}
