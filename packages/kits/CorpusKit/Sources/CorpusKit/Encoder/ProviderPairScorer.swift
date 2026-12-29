// ProviderPairScorer.swift
//
// The one concrete scorer shape both ports ship: runs a pair-logit inference
// seam in batches and checks that every span came back with exactly one
// finite logit. It never sorts, fuses or truncates the span list.

import Foundation

/// The concrete pair scorer: profile + inference seam + batch size.
///
/// `score` slices its spans into `batchSize` chunks and hands each chunk to
/// the seam with the same query, so a pool of 30 candidates times 3 spans
/// never queues 90 pairs of tokens at once.
public struct ProviderPairScorer: PairScorer {
    public let profile: CrossEncoderProfile
    /// The pair-logit seam.
    public let inference: any PairInference
    /// Pairs per seam call; clamped to a minimum of 1 at construction.
    public let batchSize: Int

    /// Default `batchSize` when the caller supplies none: the lab's
    /// `batch_size` of 8, which held FP32 latency flat on CPU.
    public static let defaultBatchSize = 8

    /// Build a scorer for `profile` over `inference`.
    ///
    /// `batchSize` below 1 is clamped to 1 at construction so the stored
    /// value always reflects the effective batch size.
    public init(profile: CrossEncoderProfile, inference: any PairInference, batchSize: Int = ProviderPairScorer.defaultBatchSize) {
        self.profile = profile
        self.inference = inference
        self.batchSize = max(1, batchSize)
    }

    public var backend: String { inference.backend }

    public var deadReason: String? { inference.deadReason }

    public func computePlacement() async -> ComputePlacement? {
        await inference.computePlacement()
    }

    public func reattemptEngine() async {
        await inference.reattemptEngine()
    }

    public func score(query: String, spans: [String]) async throws -> [Float] {
        var out: [Float] = []
        out.reserveCapacity(spans.count)
        let stride = batchSize
        var index = 0
        while index < spans.count {
            let end = min(index + stride, spans.count)
            out += try await scoreBatch(query: query, spans: Array(spans[index..<end]))
            index = end
        }
        return out
    }

    /// One seam call. Count and finiteness are checked here so a mis-wired
    /// model fails loudly instead of fusing a NaN into the head order.
    private func scoreBatch(query: String, spans: [String]) async throws -> [Float] {
        let logits = try await inference.logits(query: query, spans: spans)
        guard logits.count == spans.count else {
            throw EncoderError.inferenceFailed(
                "\(profile.modelID): seam returned \(logits.count) logits for \(spans.count) pairs")
        }
        if let bad = logits.firstIndex(where: { !$0.isFinite }) {
            throw EncoderError.inferenceFailed(
                "\(profile.modelID): seam returned a non-finite logit at pair \(bad)")
        }
        return logits
    }
}
