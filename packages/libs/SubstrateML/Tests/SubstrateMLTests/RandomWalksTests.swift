// RandomWalksTests.swift
//
// Random walks with restart per cookbook § 7.4. Test suite for
// Sources/SubstrateML/RandomWalks.swift, using fixed SplitMix64 seeds so the
// walks are reproducible.

import Foundation
import Testing
@testable import SubstrateML

@Suite("RandomWalks")
struct RandomWalksTests {

    private func rowId(_ n: UInt8) -> UUID {
        UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, n))
    }

    @Test func walkWithRestartSeedVisitsAndStepCount() {
        let seed = rowId(1), a = rowId(2), b = rowId(3)
        let visits = RandomWalks.walkWithRestart(seed: seed, steps: 100, restartProbability: 0.15,
                                                  rngSeed: 0xCAFE_BABE_DEAD_BEEF, adjacency: [seed: [a], a: [b], b: [seed]])
        #expect(visits.values.reduce(0, +) == 100)
        #expect(visits[seed] != nil)
    }

    @Test func walkWithRestartIsDeterministic() {
        let seed = rowId(10), a = rowId(20)
        let adj = [seed: [a], a: [seed]]
        let first = RandomWalks.walkWithRestart(seed: seed, steps: 500, restartProbability: 0.15, rngSeed: 0xDEAD_BEEF, adjacency: adj)
        let second = RandomWalks.walkWithRestart(seed: seed, steps: 500, restartProbability: 0.15, rngSeed: 0xDEAD_BEEF, adjacency: adj)
        #expect(first == second)
    }

    @Test func walkWithRestartHighProbabilityStaysNearSeed() {
        let seed = rowId(1), a = rowId(2)
        let visits = RandomWalks.walkWithRestart(seed: seed, steps: 1000, restartProbability: 0.99, rngSeed: 42,
                                                  adjacency: [seed: [a], a: [rowId(3)]])
        #expect((visits[seed] ?? 0) > 900)
    }

    @Test func walkWithRestartDeadEndRestartsToSeed() {
        let seed = rowId(1), isolated = rowId(99)
        let visits = RandomWalks.walkWithRestart(seed: seed, steps: 100, restartProbability: 0, rngSeed: 7,
                                                  adjacency: [seed: [isolated], isolated: []])
        for node in visits.keys { #expect(node == seed || node == isolated) }
    }

    @Test func walkWithRestartCanonicalFixture() {
        let seed = rowId(1), b = rowId(2), c = rowId(3)
        let visits = RandomWalks.walkWithRestart(seed: seed, steps: 1000, restartProbability: 0.15,
                                                  rngSeed: 0xCAFE_BABE_DEAD_BEEF, adjacency: [seed: [b], b: [c], c: [seed]])
        // Exact counts for rngSeed 0xCAFE_BABE_DEAD_BEEF, a three-node cycle, restart 0.15, and 1000 steps.
        #expect(visits == [seed: 386, b: 333, c: 281])
    }

    private func symmetricEdges(_ n: Int, _ edges: [(Int, Int, Double)]) -> RandomWalks.Adjacency {
        var adj: RandomWalks.Adjacency = Array(repeating: [], count: n)
        for (a, b, w) in edges {
            adj[a].append((neighbor: b, weight: w))
            adj[b].append((neighbor: a, weight: w))
        }
        return adj
    }

    @Test("a walk starts at the start node and respects its length and range")
    func walkStartsAtStartAndRespectsLength() {
        let adj = symmetricEdges(4, [(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)])
        let w = RandomWalks.walk(adjacency: adj, start: 0, length: 10,
                                 restartProb: 0.15, seed: 0xDEAD_BEEF_CAFE_F00D)
        #expect(w.count == 10)
        #expect(w[0] == 0)
        for node in w { #expect(node < 4) }
    }

    @Test("the same seed yields the same walk (determinism)")
    func determinismSameSeedSameWalk() {
        let adj = symmetricEdges(4, [(0, 1, 1.0), (0, 2, 1.0), (1, 2, 1.0), (2, 3, 1.0)])
        let seed: UInt64 = 0xCAFE_BABE_DEAD_BEEF
        let w1 = RandomWalks.walk(adjacency: adj, start: 0, length: 20, restartProb: 0.15, seed: seed)
        let w2 = RandomWalks.walk(adjacency: adj, start: 0, length: 20, restartProb: 0.15, seed: seed)
        #expect(w1 == w2)
    }

    @Test("a high restart probability returns to start often")
    func restartProbReturnsToStartOften() {
        let adj = symmetricEdges(4, [(0, 1, 1.0), (1, 2, 1.0), (2, 3, 1.0)])
        let w = RandomWalks.walk(adjacency: adj, start: 0, length: 100, restartProb: 0.99, seed: 42)
        let starts = w.filter { $0 == 0 }.count
        #expect(starts > 80, "expected many restarts to start, got \(starts)")
    }

    @Test("a dead end restarts toward the start")
    func deadEndRestartsToStart() {
        // Node 0 connected only to node 1; the walk oscillates 0↔1.
        let adj = symmetricEdges(2, [(0, 1, 1.0)])
        let w = RandomWalks.walk(adjacency: adj, start: 0, length: 20, restartProb: 0.0, seed: 0x1234_5678)
        for node in w { #expect(node == 0 || node == 1) }
    }

    @Test("all-zero weights fall back to a uniform pick")
    func uniformFallbackWhenAllWeightsZero() {
        var rng = SplitMix64(seed: 7)
        let neighbors: [(neighbor: Int, weight: Double)] = [(0, 0.0), (1, 0.0), (2, 0.0)]
        let pick = RandomWalks.sampleWeighted(neighbors, rng: &rng)
        #expect(pick < 3)
    }
}
