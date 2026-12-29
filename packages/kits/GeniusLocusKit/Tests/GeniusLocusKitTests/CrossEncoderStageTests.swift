// CrossEncoderStageTests.swift
//
// The retrieval-time cross-encoder column:
//
//   spans     — the windowed fallback and the span-row path select bounded,
//               non-empty texts; empty content selects nothing.
//   director  — on a 200-drawer in-memory estate: a nil directive is
//               byte-identical to a request without the field; bypass only
//               attaches a report; apply reaches the registered scorer with
//               the query and at most head × spans pairs, scores the cross
//               column for the pool (the union of every lane's winners), lets
//               the Ranker's crossRerank formula lead with the scored rows,
//               re-cuts to the caller's limit and reports applied; the
//               manifest limits clamp; an unknown profile, missing query text,
//               missing model and a failing scorer degrade with their reason
//               and the incoming order; close drops the scorer.
//   packaged  — with MOOT_CROSS_ENCODER_ASSETS set (and the CrossEncoder trait
//               on) the real Core AI classifier loads once through the
//               product's resolver and the apply reports `coreai`.
//
// This file holds the spans suite and the fakes the director cases share. The
// director and packaged cases are in CrossEncoderStageDirectorTests.swift and its
// `+Limits`, `+ScorerLifecycle` and `+StrictTranscript` extensions; transcript
// eligibility is in TranscriptEligibilityTests.swift and the summaryLine pins in
// CrossEncoderReportSummaryLineTests.swift.

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Cross-encoder span selection")
struct CrossEncoderSpanSelectionTests {
    @Test("the windowed fallback yields at most `limit` bounded, non-empty spans")
    func windowed() {
        let content = (0..<130).map { "w\($0)" }.joined(separator: " ")
        let spans = CrossEncoderStage.selectSpans(
            content: content, rows: nil, queryVector: nil, limit: 3, windowWords: 60, overlapDivisor: 2)
        #expect(spans.count == 3)
        #expect(spans.allSatisfy { !$0.isEmpty && $0.split(separator: " ").count <= 60 })
        // Spanner rule 2: starts 0, 30, 60 at window 60; the tail past word
        // 119 is not force-covered (the reference windowing).
        #expect(spans[0].hasPrefix("w0 w1 "))
        #expect(spans[2].hasPrefix("w60 ") && spans[2].hasSuffix(" w119"))
        #expect(CrossEncoderStage.selectSpans(content: "   ", rows: nil, queryVector: nil, limit: 3, windowWords: 60, overlapDivisor: 2).isEmpty)
        #expect(CrossEncoderStage.selectSpans(content: content, rows: nil, queryVector: nil, limit: 0, windowWords: 60, overlapDivisor: 2).isEmpty)
    }

    @Test("stored span rows are ranked by cosine and rebuilt from their word bounds")
    func rows() {
        let content = (0..<20).map { "w\($0)" }.joined(separator: " ")
        let rows = [
            SpanRerankVector(index: 0, int8: [10, 0], scale: 0.01, startWord: 0, endWord: 5),
            SpanRerankVector(index: 1, int8: [100, 0], scale: 0.01, startWord: 5, endWord: 10),
            SpanRerankVector(index: 2, int8: [50, 0], scale: 0.01, startWord: 10, endWord: 40),
        ]
        let spans = CrossEncoderStage.selectSpans(
            content: content, rows: rows, queryVector: [1, 0], limit: 2, windowWords: 60, overlapDivisor: 2)
        #expect(spans == ["w5 w6 w7 w8 w9", "w10 w11 w12 w13 w14 w15 w16 w17 w18 w19"])
        // A row of the wrong dimension is not this model's; with none usable the
        // fallback windows the content instead.
        let wrong = [SpanRerankVector(index: 0, int8: [1, 2, 3], scale: 1, startWord: 0, endWord: 5)]
        let fallback = CrossEncoderStage.selectSpans(
            content: content, rows: wrong, queryVector: [1, 0], limit: 2, windowWords: 60, overlapDivisor: 2)
        #expect(fallback == [content])
    }
}

// MARK: - Director

/// Records every (query, spans) it scores; a span carrying `favored` wins.
actor ScoreLog {
    var calls: [(query: String, spans: [String])] = []
    func record(_ query: String, _ spans: [String]) { calls.append((query, spans)) }
}

struct FakePairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let favored: String
    let log: ScoreLog
    let failing: Bool
    var backend: String { "fake" }
    func score(query: String, spans: [String]) async throws -> [Float] {
        await log.record(query, spans)
        if failing { throw EncoderError.inferenceFailed("fake failure") }
        return spans.map { $0.contains(favored) ? 10 : -10 }
    }
}

/// A scorer loaded on the GPU fallback that counts the rerank lane's engine
/// re-attempts.
final class FallbackPlacedPairScorer: PairScorer, @unchecked Sendable {
    let profile: CrossEncoderProfile = .minilmL6
    var backend: String { "fallback-placed" }
    private let lock = NSLock()
    private var count = 0
    var reattempts: Int { lock.withLock { count } }
    func score(query: String, spans: [String]) async throws -> [Float] { spans.map { _ in 0 } }
    func computePlacement() async -> ComputePlacement? { .fallback(.gpu, reason: "busy") }
    func reattemptEngine() async { lock.withLock { count += 1 } }
}

struct FixedStrictSpanEncoder: SpanEncoder {
    let spec: EncoderModelSpec

    func encodeQuery(_ text: String) async throws -> [Float] {
        Array(repeating: Float(1.0) / Float(384.0).squareRoot(), count: 384)
    }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        spans.map { _ in Array(repeating: Float(1.0) / Float(384.0).squareRoot(), count: 384) }
    }
}

struct GenerationFlippingPairScorer: PairScorer {
    let store: VectorStore
    let modelID: String
    let profile: CrossEncoderProfile = .minilmL6
    var backend: String { "generation-flip" }

    func score(query: String, spans: [String]) async throws -> [Float] {
        _ = try await store.beginShadowGeneration(modelIDs: [modelID])
        try await store.publishShadowGeneration(modelIDs: [modelID])
        return Array(repeating: 1, count: spans.count)
    }
}
