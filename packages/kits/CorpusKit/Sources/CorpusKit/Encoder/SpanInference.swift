// SpanInference.swift
//
// The pooled-vector inference seam a `ProviderSpanEncoder` drives.

import Foundation

public protocol SpanInference: Sendable {
    var deadReason: String? { get }
    func pooledBatch(_ texts: [String]) async throws -> [[Float]]
    func computePlacement() async -> ComputePlacement?
    func reattemptEngine() async
}
