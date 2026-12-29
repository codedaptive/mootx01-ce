// emitVerbMutateCount.swift
//
// One `substratelib.*` emit helper; SubstrateLibTelemetry.swift lists every metric.

import IntellectusLib

/// Emit `substratelib.verb.mutate_count` after a successful mutate.
///
/// - Parameters:
///   - mutationKindToken: the mutation kind token string
///   - ts:                epoch seconds (caller-supplied)
@inline(__always)
func emitVerbMutateCount(mutationKindToken: String, ts: Double) {
    Intellectus.report(.metric(
        name: SubstrateLibMetric.verbMutateCount,
        value: 1.0,
        tags: ["mutation_kind": mutationKindToken],
        ts: ts
    ))
}
