// RecallRankerTests.swift
//
// The Ranker's formula library over hand-built rows: every formula's
// arithmetic on a small fixed buffer, the parameter precedence, the
// selector contract (scores in, final ranks out) and the log line. The Rust
// twin (`recall_ranker_tests.rs`) builds the same four rows and asserts the
// same orders and values: the rows are the shared vectors.

import Foundation
import Testing
@testable import GeniusLocusKit

@Suite("RecallRanker formula library", .scratchDirectory)
struct RecallRankerTests {

    /// Four rows: `a` strong on bm25 only, `b` strong on the similarity lanes
    /// (vector, dense, span), `c` listed by every lane mid-table, `d` a
    /// lexical-only tail row. Ranks follow each column's order.
    static func rows() -> RecallCandidateBuffer {
        var buffer = RecallCandidateBuffer(capacity: 8)
        func hit(_ id: String, locus: Float = 0, bm25: Float = 0, vector: Float = 0, dense: Float = 0) -> RecallHit {
            RecallHit(id: id, drawer: nil, sources: [], score: RecallScoreVector(
                locus: locus, bm25: bm25, vector: vector, fieldFit: 0, coOccurrence: 0, temporal: 0,
                graph: 0, preference: 0, redundancyPenalty: 0, final: max(bm25, vector, dense), dense: dense),
                      explanation: [])
        }
        buffer.merge(hit: hit("a", bm25: 1.0), sourceBit: RecallCandidateBuffer.bitCorpusBM25)
        buffer.merge(hit: hit("b", vector: 1.0, dense: 1.0), sourceBit: RecallCandidateBuffer.bitVectorHamming)
        buffer.merge(hit: hit("b", vector: 1.0, dense: 1.0), sourceBit: RecallCandidateBuffer.bitVectorDense)
        buffer.merge(hit: hit("c", bm25: 0.5, vector: 0.5, dense: 0.5), sourceBit: RecallCandidateBuffer.bitCorpusBM25)
        buffer.merge(hit: hit("c", bm25: 0.5, vector: 0.5, dense: 0.5), sourceBit: RecallCandidateBuffer.bitVectorHamming)
        buffer.merge(hit: hit("c", bm25: 0.5, vector: 0.5, dense: 0.5), sourceBit: RecallCandidateBuffer.bitVectorDense)
        buffer.merge(hit: hit("d", bm25: 0.2), sourceBit: RecallCandidateBuffer.bitCorpusBM25)
        buffer.recordLaneRanks([
            "a": ["bm25": 1],
            "b": ["hamming": 1, "dense": 1],
            "c": ["bm25": 2, "hamming": 2, "dense": 2],
            "d": ["bm25": 3],
        ])
        // Span cosines: b best, c next, a and d unscored (no span rows).
        buffer.span[1] = 0.9
        buffer.span[2] = 0.6
        buffer.recordLaneOrder("span", scores: buffer.span)
        return buffer
    }

    static func context(_ formula: RecallFormula, parameters: [String: Float]? = nil,
                        laneWeight: @escaping (String) -> Float = { _ in 1.0 },
                        logPath: String? = nil) -> RecallRankContext {
        RecallRankContext(
            formula: formula, parameters: parameters ?? formula.defaultParameters, scoring: .matrixAware,
            query: "q", budget: nil, laneWeight: laneWeight, denseDiscriminationFactor: 1.0,
            pinned: [], rating: [], rrfLanes: ["bm25", "hamming", "dense"], logPath: logPath, logRunID: "run-7",
            denseSignals: [:])
    }

    static func order(_ scores: [Float], _ rows: RecallCandidateBuffer) -> [String] {
        (0..<rows.count).sorted { scores[$0] != scores[$1] ? scores[$0] > scores[$1] : rows.ids[$0] < rows.ids[$1] }
            .map { rows.ids[$0] }
    }

    @Test("raw returns the lane-max final column; discriminative scales it")
    func rawAndDiscriminative() {
        let rows = Self.rows()
        let raw = RecallRanker.score(rows: rows, context: Self.context(.raw))
        #expect(raw == rows.final[0..<rows.count].map { $0 })
        var ctx = Self.context(.discriminative)
        ctx.denseDiscriminationFactor = 0.5
        let disc = RecallRanker.score(rows: rows, context: ctx)
        #expect(disc == raw.map { $0 * 0.5 })
    }

    @Test("lexical ranks by bm25 alone; logBlend lets the similarity lanes outvote the keywords")
    func lexicalAndLogBlend() {
        let rows = Self.rows()
        #expect(Self.order(RecallRanker.score(rows: rows, context: Self.context(.lexical)), rows) == ["a", "c", "d", "b"])
        let blend = RecallRanker.score(rows: rows, context: Self.context(.logBlend))
        #expect(Self.order(blend, rows) == ["b", "c", "d", "a"], "b: every similarity lane; a: keywords only, penalised")
        // ln(1 + 1 + 1 + 1) − 0.55 × 0 for b; span is min-max normalised over the scored rows.
        #expect(abs(blend[1] - Float(log(4.0))) < 1e-6)
        let harsher = RecallRanker.score(rows: rows, context: Self.context(.logBlend, parameters: ["bm25Penalty": 5]))
        #expect(harsher[0] < harsher[3], "a larger penalty pushes the strongest keyword row below the weaker one")
    }

    @Test("rankConsensus rewards rows many lanes place high")
    func rankConsensus() {
        let rows = Self.rows()
        let scores = RecallRanker.score(rows: rows, context: Self.context(.rankConsensus))
        #expect(Self.order(scores, rows) == ["c", "b", "a", "d"], "c is top-5 in four lanes; b in three; a in one")
        // c: bm25 2, hamming 2, dense 2, span 2 → 4 × (1/62 + 0.05 + 0.02 + 0.01)
        #expect(abs(scores[2] - 4 * (1 / 62 + 0.08)) < 1e-5)
    }

    @Test("rrf sums each weighted lane's reciprocal rank; a zero weight drops the lane")
    func rrf() {
        let rows = Self.rows()
        let neutral = RecallRanker.score(rows: rows, context: Self.context(.rrf))
        #expect(abs(neutral[0] - Float(1.0 / 61)) < 1e-7, "a: bm25 rank 1 only")
        #expect(abs(neutral[2] - Float(3.0 / 62)) < 1e-7, "c: rank 2 in three lanes")
        let noBM25 = RecallRanker.score(rows: rows, context: Self.context(.rrf, laneWeight: { $0 == "bm25" ? 0 : 1 }))
        #expect(noBM25[0] == 0 && noBM25[3] == 0, "rows only the bm25 lane listed score nothing when it is excluded")
        #expect(abs(noBM25[2] - Float(2.0 / 62)) < 1e-7)
    }

    @Test("rrf over every lane the rows carry a rank for (the unionBest lane list) counts the span order too")
    func rrfOverEveryRankedLane() {
        let rows = Self.rows()
        var context = Self.context(.rrf)
        context.rrfLanes = RecallCandidateBuffer.laneRankKeys
        let scores = RecallRanker.score(rows: rows, context: context)
        #expect(abs(scores[0] - Float(1.0 / 61)) < 1e-7, "a: bm25 rank 1, no span row")
        #expect(abs(scores[1] - Float(3.0 / 61)) < 1e-7, "b: rank 1 in hamming, dense and span")
        #expect(abs(scores[2] - Float(4.0 / 62)) < 1e-7, "c: rank 2 in bm25, hamming, dense and span")
        #expect(abs(scores[3] - Float(1.0 / 63)) < 1e-7, "d: bm25 rank 3 only")
        #expect(scores.allSatisfy { $0 > 0 }, "every ranked row scores under rrf: no lane list, no score")
    }

    @Test("crossRerank lifts every scored row above every unscored row and orders the head by logit")
    func crossRerank() {
        var rows = Self.rows()
        rows.cross[0] = -1.5
        rows.cross[2] = 2.25
        let scores = RecallRanker.score(rows: rows, context: Self.context(.crossRerank))
        #expect(Self.order(scores, rows) == ["c", "a", "b", "d"], "scored rows first (c then a by logit), then the incoming order")
    }

    @Test("weighted with uniform budget and neutral weights is the column sum plus the agreement bonus, span included")
    func weighted() {
        let rows = Self.rows()
        let scores = RecallRanker.score(rows: rows, context: Self.context(.weighted))
        // Uniform budget: locus/bm25/vector/span/cross/matrix 0.25 each; vector split half
        // Hamming, half dense. The span column (b 0.9, c 0.6, a and d unscored) normalises
        // over the pool to b 1.0, c 2/3, a and d 0; cross is unscored throughout and reads 0.
        // c: 0.25×0.5 + 0.125×0.5 + 0.125×0.5 + 0.25×(2/3) + agreement 0.05 × 3/5 ≈ 0.4467;
        // b: 0.125 + 0.125 + 0.25 + 0.05 × 2/5 = 0.52; a: 0.25 + 0.05 × 1/5 = 0.26; d: 0.05 + 0.01.
        let expectedC: Float = 0.25 * 0.5 + 0.125 * 0.5 + 0.125 * 0.5 + 0.25 * (0.6 / 0.9) + 0.05 * 3 / 5
        #expect(abs(scores[2] - expectedC) < 1e-6)
        #expect(Self.order(scores, rows) == ["b", "c", "a", "d"], "the span column lifts b above c")
        // The span term rides its lane key: at weight 0 the pre-span sum returns.
        let noSpan = RecallRanker.score(rows: rows, context: Self.context(.weighted, laneWeight: { $0 == "span" ? 0 : 1 }))
        let expectedCNoSpan: Float = 0.25 * 0.5 + 0.125 * 0.5 + 0.125 * 0.5 + 0.05 * 3 / 5
        #expect(abs(noSpan[2] - expectedCNoSpan) < 1e-6)
        #expect(Self.order(noSpan, rows) == ["c", "b", "a", "d"])
    }
}
