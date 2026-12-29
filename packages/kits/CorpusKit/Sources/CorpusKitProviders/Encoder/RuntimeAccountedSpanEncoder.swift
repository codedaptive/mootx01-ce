// RuntimeAccountedSpanEncoder.swift
//
// The runtime-accounted lifetime wrapper of a loaded span encoder.

import Foundation
import CorpusKit

/// Lifetime wrapper for a loaded span encoder; inference and numerics are
/// delegated unchanged to the existing provider.
struct RuntimeAccountedSpanEncoder: SpanEncoder {
    let base: any SpanEncoder
    private let allocation: RuntimeModelAllocationLease

    init(_ base: any SpanEncoder, allocation: RuntimeModelAllocationLease) {
        self.base = base
        self.allocation = allocation
    }

    var spec: EncoderModelSpec { base.spec }
    var deadReason: String? { base.deadReason }
    func encodeQuery(_ text: String) async throws -> [Float] { try await base.encodeQuery(text) }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { try await base.encodeSpans(spans) }
    func computePlacement() async -> ComputePlacement? { await base.computePlacement() }
    func reattemptEngine() async { await base.reattemptEngine() }
}
