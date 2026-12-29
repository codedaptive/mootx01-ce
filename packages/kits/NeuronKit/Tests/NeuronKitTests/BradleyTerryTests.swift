// BradleyTerryTests.swift
//
// Conformance, determinism, and convergence tests for the
// Bradley-Terry batch MLE ranker.
// Covers: Tournament/BradleyTerry.swift,
// Tournament/BradleyTerryScore.swift, Tournament/PairwiseOutcome.swift
// — the score and outcome value types are exercised through the fitter
// they exist for.
//
// ISOLATION NOTE
// Every test is declared `async` and holds the shared Intellectus lock
// (IntellectusTestLock.swift), because bradleyTerry() emits to the global
// Intellectus singleton. A concurrent telemetry test that has enabled
// monitoring and installed a capturing sink would see extra emissions from
// this suite, corrupting its exact-count assertions. Shared emitters run
// together but exclude telemetry captures across suite boundaries without
// blocking any thread (cooperative suspension via CheckedContinuation).

import Testing
import Foundation
@testable import NeuronKit

@Suite("Bradley-Terry batch MLE ranker")
struct BradleyTerryTests {

    // MARK: - Fixtures

    /// A strongly-connected transitive-DOMINANCE ladder. A beats B and
    /// C decisively, B beats C decisively, and a single C-beats-A result
    /// closes the directed cycle so the win graph is strongly connected
    /// and the MLE is finite. Records: A>B ×3, B>C ×3, A>C ×3, C>A ×1.
    /// Win/loss: A 6-1, B 3-3, C 1-6 → expected order A > B > C.
    ///
    /// (A pure transitive fixture with no reverse result — A>B, B>C,
    /// A>C only — has a competitor that never wins (C) and one that
    /// never loses (A); its MLE is not finite, so the fitter throws
    /// .disconnectedComparisonGraph on it. That case is asserted in
    /// pureTransitiveIsNotFinite. The "known ranking" requirement is
    /// served by this strongly-connected ladder.)
    private var dominanceLadder: [PairwiseOutcome] {
        [
            PairwiseOutcome(winner: "A", loser: "B", count: 3),
            PairwiseOutcome(winner: "B", loser: "C", count: 3),
            PairwiseOutcome(winner: "A", loser: "C", count: 3),
            PairwiseOutcome(winner: "C", loser: "A", count: 1),
        ]
    }

    // MARK: - Determinism

    @Test("same inputs produce bit-for-bit identical scores")
    func sameInputsProduceBitForBitIdenticalScores() async throws {
        try await withSharedIntellectusLock {
            let first = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            let second = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(first == second)
            // Equatable on Double is bit-exact; assert CI bounds explicitly
            // too so a regression in the SE path cannot hide behind ==.
            for (a, b) in zip(first, second) {
                #expect(a.strength == b.strength)
                #expect(a.confidenceLow == b.confidenceLow)
                #expect(a.confidenceHigh == b.confidenceHigh)
            }
        }
    }

    @Test("ranking is invariant to input order")
    func rankingIsInvariantToInputOrder() async throws {
        try await withSharedIntellectusLock {
            let forward = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            let reversed = try bradleyTerry(outcomes: dominanceLadder.reversed(), now: Date(timeIntervalSince1970: 1_000_000))
            // Shuffled into a third arbitrary permutation.
            let shuffled = try bradleyTerry(outcomes: [
                dominanceLadder[2], dominanceLadder[0],
                dominanceLadder[3], dominanceLadder[1],
            ], now: Date(timeIntervalSince1970: 1_000_000))
            #expect(forward == reversed)
            #expect(forward == shuffled)
        }
    }

    // MARK: - Known ranking

    @Test("transitive dominance ranks A over B over C")
    func transitiveDominanceRanksAOverBOverC() async throws {
        try await withSharedIntellectusLock {
            let scores = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(scores.map(\.competitorID) == ["A", "B", "C"])
            #expect(scores[0].strength > scores[1].strength)
            #expect(scores[1].strength > scores[2].strength)
            // A is the strongest competitor.
            let strongest = scores.max { $0.strength < $1.strength }
            #expect(strongest?.competitorID == "A")
        }
    }

    @Test("every score has a finite confidence interval bracketing strength")
    func everyScoreHasFiniteConfidenceIntervalBracketingStrength() async throws {
        try await withSharedIntellectusLock {
            let scores = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            for score in scores {
                #expect(score.strength.isFinite)
                #expect(score.confidenceLow.isFinite)
                #expect(score.confidenceHigh.isFinite)
                #expect(score.confidenceLow <= score.strength)
                #expect(score.strength <= score.confidenceHigh)
            }
        }
    }

    // MARK: - Symmetric / tied fixture

    @Test("symmetric outcomes produce equal strengths and overlapping CIs")
    func symmetricOutcomesProduceEqualStrengthsAndOverlappingCIs() async throws {
        try await withSharedIntellectusLock {
            // Every pair splits 1-1: a fully symmetric round-robin. All
            // strengths must be equal (0 on the sum-to-zero log scale) and
            // the CIs identical, hence overlapping.
            let symmetric = [
                PairwiseOutcome(winner: "A", loser: "B"),
                PairwiseOutcome(winner: "B", loser: "A"),
                PairwiseOutcome(winner: "B", loser: "C"),
                PairwiseOutcome(winner: "C", loser: "B"),
                PairwiseOutcome(winner: "A", loser: "C"),
                PairwiseOutcome(winner: "C", loser: "A"),
            ]
            let scores = try bradleyTerry(outcomes: symmetric, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(scores.count == 3)
            for score in scores {
                #expect(abs(score.strength - 0.0) <= 1e-9)
            }
            // CIs all coincide → trivially overlapping.
            let lows = Set(scores.map { ($0.confidenceLow * 1e9).rounded() })
            let highs = Set(scores.map { ($0.confidenceHigh * 1e9).rounded() })
            #expect(lows.count == 1)
            #expect(highs.count == 1)
            // And the interval genuinely brackets 0.
            #expect(scores[0].confidenceLow < 0.0)
            #expect(scores[0].confidenceHigh > 0.0)
        }
    }

    // MARK: - count aggregation

    @Test("count aggregation equals repeated single outcomes")
    func countAggregationEqualsRepeatedSingleOutcomes() async throws {
        try await withSharedIntellectusLock {
            let aggregated = [
                PairwiseOutcome(winner: "A", loser: "B", count: 5),
                PairwiseOutcome(winner: "B", loser: "A", count: 2),
            ]
            var expanded: [PairwiseOutcome] = []
            for _ in 0..<5 { expanded.append(PairwiseOutcome(winner: "A", loser: "B")) }
            for _ in 0..<2 { expanded.append(PairwiseOutcome(winner: "B", loser: "A")) }
            // Separate the two try-calls to avoid try-inside-#expect.
            let scoresAggregated = try bradleyTerry(outcomes: aggregated, now: Date(timeIntervalSince1970: 1_000_000))
            let scoresExpanded = try bradleyTerry(outcomes: expanded, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(scoresAggregated == scoresExpanded)
        }
    }

    @Test("non-positive count contributes nothing")
    func nonPositiveCountContributesNothing() async throws {
        try await withSharedIntellectusLock {
            let withZero = dominanceLadder + [
                PairwiseOutcome(winner: "A", loser: "B", count: 0),
                PairwiseOutcome(winner: "C", loser: "B", count: -4),
            ]
            // Separate try-calls to avoid try-inside-#expect.
            let baselineScores = try bradleyTerry(outcomes: dominanceLadder, now: Date(timeIntervalSince1970: 1_000_000))
            let withZeroScores = try bradleyTerry(outcomes: withZero, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(baselineScores == withZeroScores)
        }
    }

    // MARK: - Self-pairing and empty input

    @Test("self-pairing throws")
    func selfPairingThrows() async throws {
        try await withSharedIntellectusLock {
            let bad = [PairwiseOutcome(winner: "A", loser: "A")]
            #expect(throws: MOOTx01Error.selfPairing(competitor: "A")) {
                try bradleyTerry(outcomes: bad, now: Date(timeIntervalSince1970: 1_000_000))
            }
        }
    }

    @Test("empty input returns empty")
    func emptyInputReturnsEmpty() async throws {
        try await withSharedIntellectusLock {
            // Use a let binding to avoid try-inside-#expect.
            let result = try bradleyTerry(outcomes: [], now: Date(timeIntervalSince1970: 1_000_000))
            #expect(result == [])
        }
    }

    // MARK: - Convergence / stationarity

    @Test("converges to a stationary point satisfying the MM condition")
    func convergesToStationaryPointSatisfyingMMCondition() async throws {
        try await withSharedIntellectusLock {
            // A larger, irregular but strongly-connected tournament that
            // requires several MM sweeps. After fitting, the returned
            // strengths must satisfy the BT stationarity condition: for
            // each competitor i, p_i ≈ w_i / Σ_j n_ij/(p_i+p_j).
            let outcomes = [
                PairwiseOutcome(winner: "alpha", loser: "bravo", count: 7),
                PairwiseOutcome(winner: "bravo", loser: "alpha", count: 2),
                PairwiseOutcome(winner: "bravo", loser: "charlie", count: 5),
                PairwiseOutcome(winner: "charlie", loser: "bravo", count: 4),
                PairwiseOutcome(winner: "charlie", loser: "delta", count: 6),
                PairwiseOutcome(winner: "delta", loser: "charlie", count: 3),
                PairwiseOutcome(winner: "delta", loser: "alpha", count: 2),
                PairwiseOutcome(winner: "alpha", loser: "delta", count: 8),
                PairwiseOutcome(winner: "alpha", loser: "charlie", count: 3),
                PairwiseOutcome(winner: "charlie", loser: "alpha", count: 1),
            ]
            let scores = try bradleyTerry(outcomes: outcomes, now: Date(timeIntervalSince1970: 1_000_000))
            #expect(scores.count == 4)

            // Reconstruct tallies to verify stationarity independently.
            let ids = scores.map(\.competitorID).sorted()
            var index: [String: Int] = [:]
            for (slot, id) in ids.enumerated() { index[id] = slot }
            let n = ids.count
            var wins = [Double](repeating: 0, count: n)
            var pairCount = [[Double]](repeating: [Double](repeating: 0, count: n), count: n)
            for outcome in outcomes {
                let i = index[outcome.winner]!, j = index[outcome.loser]!
                wins[i] += Double(outcome.count)
                pairCount[i][j] += Double(outcome.count)
                pairCount[j][i] += Double(outcome.count)
            }
            var p = [Double](repeating: 0, count: n)
            for score in scores { p[index[score.competitorID]!] = exp(score.strength) }

            for i in 0..<n {
                var denom = 0.0
                for j in 0..<n where j != i {
                    if pairCount[i][j] != 0 { denom += pairCount[i][j] / (p[i] + p[j]) }
                }
                let stationaryP = wins[i] / denom
                // Relative residual at the fixed point must be ~epsilon.
                #expect(abs(p[i] - stationaryP) <= max(1e-7, abs(p[i]) * 1e-6))
            }
        }
    }

    // MARK: - Disconnected graph

    @Test("disconnected components throw")
    func disconnectedComponentsThrow() async throws {
        try await withSharedIntellectusLock {
            // Two strongly-connected islands that never play each other:
            // {A,B} and {C,D}: no comparison links the two groups.
            let islands = [
                PairwiseOutcome(winner: "A", loser: "B"),
                PairwiseOutcome(winner: "B", loser: "A"),
                PairwiseOutcome(winner: "C", loser: "D"),
                PairwiseOutcome(winner: "D", loser: "C"),
            ]
            #expect(throws: MOOTx01Error.disconnectedComparisonGraph) {
                try bradleyTerry(outcomes: islands, now: Date(timeIntervalSince1970: 1_000_000))
            }
        }
    }

    @Test("pure transitive ranking is not finite")
    func pureTransitiveIsNotFinite() async throws {
        try await withSharedIntellectusLock {
            // A>B, B>C, A>C with no reverse result: C never wins, A never
            // loses. The win graph is connected but NOT strongly connected,
            // so the MLE is not finite and the fitter throws.
            let pureTransitive = [
                PairwiseOutcome(winner: "A", loser: "B"),
                PairwiseOutcome(winner: "B", loser: "C"),
                PairwiseOutcome(winner: "A", loser: "C"),
            ]
            #expect(throws: MOOTx01Error.disconnectedComparisonGraph) {
                try bradleyTerry(outcomes: pureTransitive, now: Date(timeIntervalSince1970: 1_000_000))
            }
        }
    }
}
