// RecallRankerTests+RankUtility.swift
//
// RecallRankerTests: the rank-utility formulas (logAgreement, softOr, softAnd),
// evidence and the cross-column read (suite declared in RecallRankerTests.swift).

import Foundation
import Testing
@testable import GeniusLocusKit

extension RecallRankerTests {

    // The rank-utility formulas over the four rows (N = 4): u(1) = 0.875,
    // u(2) = 0.625, u(3) = 0.375, the worst 0.125. Default lanes bm25, dense,
    // span and cross (no cross order here); a: bm25 1; b: dense 1, span 1;
    // c: bm25 2, dense 2, span 2; d: bm25 3.
    /// Twin of Rust `a_lane_rank_past_the_pool_is_the_worst_utility`.
    @Test("a lane rank past the pool size is the worst utility: logAgreement stays finite and the log prints null for a non-finite number")
    func aLaneRankPastThePoolIsTheWorstUtility() {
        var rows = Self.rows()
        // d is listed by the lexical lane alone; a position deep in the
        // depth-1000 list is past the four-row pool.
        rows.laneRank["bm25"]![3] = 999
        let agreement = RecallRanker.score(rows: rows, context: Self.context(.logAgreement))
        #expect(agreement[3].isFinite)
        #expect(abs(Double(agreement[3]) - Foundation.log(0.5 / 4)) < 1e-5, "the worst utility, 0.5 / n")
        let softAnd = RecallRanker.score(rows: rows, context: Self.context(.softAnd))
        #expect(softAnd[3].isFinite && softAnd[3] >= 0 && softAnd[3] <= 1)
        #if MOOTX01_DEVELOPER
        // The signal log exists only in developer mode.
        #expect(RecallSignalLog.num(.nan) == "null")
        #expect(RecallSignalLog.num(.infinity) == "null")
        #expect(RecallSignalLog.num(0.5) == "0.500000")
        #endif
    }

    @Test("logAgreement, softOr and softAnd read the rank utilities of the participating lanes; a missing lane drops out")
    func rankUtilityFormulas() {
        let rows = Self.rows()
        let agreement = RecallRanker.score(rows: rows, context: Self.context(.logAgreement))
        #expect(abs(agreement[0] - Float(log(0.875))) < 1e-6, "a: one lane at rank 1")
        #expect(abs(agreement[1] - Float(log(0.875))) < 1e-6, "b: two lanes at rank 1 agree")
        #expect(abs(agreement[2] - Float(log(0.625))) < 1e-6)
        #expect(abs(agreement[3] - Float(log(0.375))) < 1e-6)
        #expect(Self.order(agreement, rows) == ["a", "b", "c", "d"])
        let softOr = RecallRanker.score(rows: rows, context: Self.context(.softOr))
        let softAnd = RecallRanker.score(rows: rows, context: Self.context(.softAnd))
        for (i, u) in [0.875, 0.875, 0.625, 0.375].enumerated() {
            #expect(abs(softOr[i] - Float(u)) < 1e-6, "agreeing lanes: the power mean is the utility")
            #expect(abs(softAnd[i] - Float(u)) < 1e-6)
        }
    }

    @Test("at missing=1 a participating lane that did not rank the row counts at the worst utility")
    func rankUtilityMissingLanesCountWorst() {
        let rows = Self.rows()
        var parameters = RecallFormula.logAgreement.defaultParameters
        parameters["missing"] = 1
        // Four participating lanes (cross has no order, so it is the worst for every row).
        let agreement = RecallRanker.score(rows: rows, context: Self.context(.logAgreement, parameters: parameters))
        #expect(abs(agreement[0] - Float((log(0.875) + 3 * log(0.125)) / 4)) < 1e-6)
        #expect(abs(agreement[2] - Float((3 * log(0.625) + log(0.125)) / 4)) < 1e-6)
        #expect(Self.order(agreement, rows) == ["c", "b", "a", "d"], "three mid ranks beat one top rank with three misses")
        parameters["p"] = 2
        let softOr = RecallRanker.score(rows: rows, context: Self.context(.softOr, parameters: parameters))
        #expect(abs(softOr[0] - Float((0.203125).squareRoot())) < 1e-6)
        #expect(abs(softOr[1] - 0.625) < 1e-6)
        #expect(Self.order(softOr, rows) == ["b", "c", "a", "d"], "two top ranks carry the OR")
        let softAnd = RecallRanker.score(rows: rows, context: Self.context(.softAnd, parameters: parameters))
        #expect(abs(softAnd[0] - Float(1 - (0.578125).squareRoot())) < 1e-6)
        #expect(abs(softAnd[2] - Float(1 - (0.296875).squareRoot())) < 1e-6)
        #expect(Self.order(softAnd, rows) == ["c", "b", "a", "d"], "the weakest lane decides the AND")
    }

    @Test("a row no participating lane ranked scores the floor of one lane at the worst utility")
    func rankUtilityFloor() {
        let rows = Self.rows()
        let onlyCross: [String: Float] = ["w_cross": 1, "missing": 0]
        let agreement = RecallRanker.score(rows: rows, context: Self.context(.logAgreement, parameters: onlyCross))
        let softOr = RecallRanker.score(rows: rows, context: Self.context(.softOr, parameters: onlyCross))
        let softAnd = RecallRanker.score(rows: rows, context: Self.context(.softAnd, parameters: onlyCross))
        for i in 0..<rows.count {
            #expect(abs(agreement[i] - Float(log(0.125))) < 1e-6)
            #expect(abs(softOr[i] - 0.125) < 1e-6)
            #expect(abs(softAnd[i] - 0.125) < 1e-6)
        }
    }

    @Test("evidence sums each participating lane's learned bits for the row's rank bucket")
    func evidence() {
        let rows = Self.rows()
        #expect([0, 1, 3, 5, 10, 20, 50, 51, 400].map(RecallRanker.evidenceBucket(rank:)) == [7, 0, 1, 2, 3, 4, 5, 6, 6])
        var table = RecallFormula.evidence.defaultParameters
        table["w_bm25"] = 2
        table["e_bm25_0"] = 2; table["e_bm25_1"] = 1
        table["e_dense_0"] = 3
        table["e_span_0"] = 1; table["e_span_7"] = -1
        let scores = RecallRanker.score(rows: rows, context: Self.context(.evidence, parameters: table))
        #expect(scores == [3, 4, 2, 1], "a: 2×2 − 1 (no span); b: 3 + 1; c: 2×1 (dense and span rank 2 carry no entry); d: 2×1 − 1")
        #expect(Self.order(scores, rows) == ["b", "a", "c", "d"])
    }

    @Test("the rank-utility formulas ask for the cross column only at a positive w_cross")
    func readsCrossFollowsTheParameters() {
        #expect(RecallFormula.evidence.readsCross(parameters: RecallFormula.evidence.defaultParameters))
        #expect(!RecallFormula.softOr.readsCross(parameters: ["w_cross": 0]))
        #expect(RecallFormula.crossRerank.readsCross(parameters: [:]))
        #expect(!RecallFormula.weighted.readsCross(parameters: [:]))
    }
}
