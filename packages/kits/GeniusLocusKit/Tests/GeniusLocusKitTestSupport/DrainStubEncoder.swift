// DrainStubEncoder.swift
//
// The stub span encoder the duty-drain suites register on their estates.

import CorpusKit

/// A four-dimensional encoder whose vectors depend only on span length.
public struct DrainStubEncoder: SpanEncoder {
    public let spec = EncoderModelSpec(modelID: "drain-w4", modelVersion: "1", dim: 4,
        queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "drain",
        windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 512)
    public init() {}
    public func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
    public func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        spans.map { span in var v = [Float](repeating: 0, count: 4); v[span.utf8.count % 4] = 1; return v }
    }
}
