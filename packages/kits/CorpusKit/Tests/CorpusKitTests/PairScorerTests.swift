// PairScorerTests.swift
//
// The provider pair scorer keeps span order across batch boundaries and
// refuses a seam that returns the wrong count or a non-finite logit.
//
// Failure modes: a batch boundary that drops or reorders spans (the stage
// would fuse a logit against the wrong candidate), a NaN that survives into
// fusion.

import Testing
import Foundation
@testable import CorpusKit

/// Records every (query, span batch) the fake seam receives and returns a
/// logit derived from the span text so two spans differ.
private actor PairRecorder {
    var batches: [(String, [String])] = []
    func record(_ query: String, _ spans: [String]) { batches.append((query, spans)) }
}

private struct FakePairInference: PairInference {
    let recorder: PairRecorder
    /// When set, every batch returns this many logits regardless of input.
    var forcedCount: Int? = nil
    /// When set, the logit at this pair index (within a batch) is NaN.
    var poisonIndex: Int? = nil

    var backend: String { "fake" }

    func logits(query: String, spans: [String]) async throws -> [Float] {
        await recorder.record(query, spans)
        let count = forcedCount ?? spans.count
        return (0..<count).map { i in
            if i == poisonIndex { return Float.nan }
            let span = i < spans.count ? spans[i] : ""
            return Float(span.utf8.count) - Float(query.utf8.count) / 10
        }
    }
}

/// A seam that reports a GPU fallback and counts re-attempts.
private final class PlacedPairInference: PairInference, @unchecked Sendable {
    private let lock = NSLock()
    private var reattempts = 0
    var backend: String { "placed" }
    func logits(query: String, spans: [String]) async throws -> [Float] { spans.map { _ in 0 } }
    func computePlacement() async -> ComputePlacement? { .fallback(.gpu, reason: "busy") }
    func reattemptEngine() async { lock.withLock { reattempts += 1 } }
    var reattemptCount: Int { lock.withLock { reattempts } }
}

@Suite("ProviderPairScorer over a fake seam")
struct ProviderPairScorerTests {

    @Test("the scorer reports the seam's placement and forwards the engine re-attempt; a seam with no unit choice reports none")
    func reportsTheSeamsPlacement() async {
        let seam = PlacedPairInference()
        let scorer = ProviderPairScorer(profile: .minilmL6, inference: seam)
        #expect(await scorer.computePlacement() == .fallback(.gpu, reason: "busy"))
        await scorer.reattemptEngine()
        #expect(seam.reattemptCount == 1)
        let plain = ProviderPairScorer(profile: .minilmL6, inference: FakePairInference(recorder: PairRecorder()))
        #expect(await plain.computePlacement() == nil)
    }

    @Test("one logit per span, order kept across batch boundaries, same query every batch")
    func orderAcrossBatches() async throws {
        let recorder = PairRecorder()
        let scorer = ProviderPairScorer(
            profile: .minilmL6, inference: FakePairInference(recorder: recorder), batchSize: 2)
        let spans = ["a", "bb", "ccc", "dddd", "eeeee"]
        #expect(scorer.backend == "fake")
        let logits = try await scorer.score(query: "q", spans: spans)
        #expect(logits.count == spans.count)
        // The fake keys the logit off the span length, so order is checkable.
        #expect(logits == spans.map { Float($0.utf8.count) - 0.1 })
        let batches = await recorder.batches
        #expect(batches.map(\.1) == [["a", "bb"], ["ccc", "dddd"], ["eeeee"]])
        #expect(batches.allSatisfy { $0.0 == "q" })
    }

    @Test("an empty span list returns empty without touching the seam")
    func emptySpans() async throws {
        let recorder = PairRecorder()
        let scorer = ProviderPairScorer(profile: .minilmL6, inference: FakePairInference(recorder: recorder))
        let logits = try await scorer.score(query: "q", spans: [])
        #expect(logits.isEmpty)
        #expect(await recorder.batches.isEmpty)
    }

    @Test("a batch size below 1 is stored as 1")
    func batchSizeFloor() {
        // Checks the stored batch size directly. It must read as 1.
        let scorer = ProviderPairScorer(
            profile: .minilmL6, inference: FakePairInference(recorder: PairRecorder()), batchSize: 0)
        #expect(scorer.batchSize == 1)
    }

    @Test("a batch size below 1 acts as 1")
    func batchFloor() async throws {
        let recorder = PairRecorder()
        let scorer = ProviderPairScorer(
            profile: .minilmL6, inference: FakePairInference(recorder: recorder), batchSize: 0)
        _ = try await scorer.score(query: "q", spans: ["a", "b", "c"])
        #expect(await recorder.batches.count == 3)
    }

    @Test("a seam that returns the wrong count is inferenceFailed")
    func wrongCount() async throws {
        let recorder = PairRecorder()
        let scorer = ProviderPairScorer(
            profile: .minilmL6, inference: FakePairInference(recorder: recorder, forcedCount: 1), batchSize: 8)
        await #expect(throws: EncoderError.self) {
            _ = try await scorer.score(query: "q", spans: ["a", "b"])
        }
        do {
            _ = try await scorer.score(query: "q", spans: ["a", "b"])
        } catch let error as EncoderError {
            guard case .inferenceFailed(let message) = error else {
                Issue.record("wrong error class: \(error)"); return
            }
            #expect(message.contains("1 logits for 2 pairs"))
        }
    }

    @Test("a non-finite logit is inferenceFailed and names the pair")
    func nonFinite() async throws {
        let recorder = PairRecorder()
        let scorer = ProviderPairScorer(
            profile: .minilmL6, inference: FakePairInference(recorder: recorder, poisonIndex: 1), batchSize: 8)
        do {
            _ = try await scorer.score(query: "q", spans: ["a", "b", "c"])
            Issue.record("expected a throw")
        } catch let error as EncoderError {
            guard case .inferenceFailed(let message) = error else {
                Issue.record("wrong error class: \(error)"); return
            }
            #expect(message.contains("non-finite logit at pair 1"))
        }
    }
}
