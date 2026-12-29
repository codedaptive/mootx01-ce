// emitVerbRecallCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.recall_count` after a recall call returns.
///
/// Note: recall is a pure read — it always emits on completion
/// (regardless of result count, which may be zero). The count is
/// included as a tag for drill-down.
///
/// - Parameters:
///   - resultCount: number of rows returned by the recall
///   - ts:          epoch seconds (caller-supplied)
@inline(__always)
func emitVerbRecallCount(resultCount: Int, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbRecallCount,
        value: 1.0,
        tags: ["result_count": "\(resultCount)"],
        ts: ts
    ))
}
