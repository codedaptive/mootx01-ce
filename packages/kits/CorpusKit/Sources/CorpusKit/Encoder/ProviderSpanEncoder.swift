// ProviderSpanEncoder.swift
//
// The one concrete encoder shape both ports ship: applies the spec's prefixes,
// runs a pooled inference seam in batches and L2-normalises every vector
// through the substrate's conformance-gated `FloatVecOps.l2Normalize`.

import Foundation
import SubstrateKernel

/// The concrete span encoder: spec + pooled inference seam + batch size.
///
/// `encodeSpans` slices its input into `batchSize` chunks and hands each
/// chunk to the seam; the manifest key `encoder_batch` (16 on iOS, 64
/// elsewhere) sets `batchSize` at activation so a phone never queues 64
/// spans of tokens at once.
public struct ProviderSpanEncoder: SpanEncoder {
    public let spec: EncoderModelSpec
    /// The pooled-vector seam.
    public let inference: any SpanInference
    /// Spans per seam call in `encodeSpans`; values below 1 act as 1.
    public let batchSize: Int

    /// Default `batchSize` when activation supplies none: the non-iOS
    /// `encoder_batch` default.
    public static let defaultBatchSize = 64

    /// Build an encoder for `spec` over `inference`.
    public init(spec: EncoderModelSpec, inference: any SpanInference, batchSize: Int = ProviderSpanEncoder.defaultBatchSize) {
        self.spec = spec
        self.inference = inference
        self.batchSize = batchSize
    }

    public func encodeQuery(_ text: String) async throws -> [Float] {
        try await encodeBatch([spec.queryPrefix + text])[0]
    }

    public var deadReason: String? { inference.deadReason }

    public func computePlacement() async -> ComputePlacement? {
        await inference.computePlacement()
    }

    public func reattemptEngine() async {
        await inference.reattemptEngine()
    }

    public func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        var out: [[Float]] = []
        out.reserveCapacity(spans.count)
        let stride = max(1, batchSize)
        var index = 0
        while index < spans.count {
            let end = min(index + stride, spans.count)
            out += try await encodeBatch(spans[index..<end].map { spec.docPrefix + $0 })
            index = end
        }
        return out
    }

    /// One seam call: pooled vectors in, unit vectors out. Dimension and
    /// count are checked here so a mis-wired model fails loudly instead of
    /// writing wrong-length rows.
    private func encodeBatch(_ texts: [String]) async throws -> [[Float]] {
        let pooled = try await inference.pooledBatch(texts)
        guard pooled.count == texts.count else {
            throw EncoderError.inferenceFailed(
                "\(spec.modelID): seam returned \(pooled.count) vectors for \(texts.count) texts")
        }
        return try pooled.map { vector in
            // Empty text has no direction: the zero vector dots to 0 against
            // every query and never wins a span.
            if vector.isEmpty { return [Float](repeating: 0, count: spec.dim) }
            guard vector.count == spec.dim else {
                throw EncoderError.inferenceFailed(
                    "\(spec.modelID): seam returned dim \(vector.count), spec dim \(spec.dim)")
            }
            return FloatVecOps.l2Normalize(vector)
        }
    }
}
