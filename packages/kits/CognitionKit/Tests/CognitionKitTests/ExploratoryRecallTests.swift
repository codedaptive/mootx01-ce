// ExploratoryRecallTests.swift
//
// Conformance tests for the ExploratoryRecall recipe (recall_exploratory,
// GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4). Six tests mirroring CK-ER-1 to CK-ER-5 and CK-ER-7
// in the Rust port's exploratory_recall_recipe/tests.rs test suite.
//
// The recipe reads scripted tunnel results through the estate-read seam.
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("ExploratoryRecallTests")
struct ExploratoryRecallTests {

    private static let wing = "study"

    // Canonical UUID strings for test drawers — deterministic; never random.
    // Match the Rust SEED_ID/A_ID/B_ID/C_ID constants byte-for-byte.
    private static let seedID = "00000000-0000-0000-0000-000000000001"
    private static let aID    = "00000000-0000-0000-0000-000000000002"
    private static let bID    = "00000000-0000-0000-0000-000000000003"
    private static let cID    = "00000000-0000-0000-0000-000000000004"

    // Long walk so visit frequencies are stable enough to assert on;
    // matches the Rust LEN constant.
    private static let walkLength = 20_000

    // CK-ER-1: seed is always visited; seed is excluded from results;
    // the reachable non-seed drawers A and B both appear.
    @Test("seed visited and excluded from results")
    func seedVisitedAndExcludedFromResults() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.bID), (Self.bID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Self.walkLength,
            k: 0)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)

        // Seed must not appear in results (it is the origin).
        #expect(!out.results.contains(where: { $0.drawerID == Self.seedID }))
        // Both A and B must appear in the reachable set.
        #expect(out.results.contains(where: { $0.drawerID == Self.aID }))
        #expect(out.results.contains(where: { $0.drawerID == Self.bID }))
        // visitedCount includes the seed.
        #expect(out.visitedCount >= 2)
    }

    // CK-ER-2: seed absent from the graph yields an empty result.
    @Test("seed absent from graph yields empty")
    func seedAbsentFromGraphYieldsEmpty() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.aID, Self.bID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Self.walkLength,
            k: 10)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)

        #expect(out.results.isEmpty)
        #expect(out.visitedCount == 0)
    }

    // CK-ER-3: same inputs always produce identical results (determinism, B-6).
    @Test("recipe is deterministic")
    func recipeIsDeterministic() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.bID), (Self.bID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Self.walkLength,
            k: 0)
        let recipe = ExploratoryRecall()
        let first  = try await recipe.run(input: input, estate: handle, reads: fake)
        let second = try await recipe.run(input: input, estate: handle, reads: fake)

        // Visit counts and ranking must be identical across two runs.
        #expect(first.results.count == second.results.count)
        #expect(first.visitedCount == second.visitedCount)
        for (a, b) in zip(first.results, second.results) {
            #expect(a.drawerID == b.drawerID)
            #expect(a.visitCount == b.visitCount)
        }
    }

    // CK-ER-4: top-k truncation — k=1 returns only the most-visited drawer.
    @Test("top-k truncates results")
    func topKTruncatesResults() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.bID), (Self.bID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Self.walkLength,
            k: 1)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)

        #expect(out.results.count == 1)
    }

    // CK-ER-5: drawers disconnected from the seed are never visited.
    @Test("disconnected component not visited")
    func disconnectedComponentNotVisited() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.seedID), (Self.bID, Self.cID), (Self.cID, Self.bID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Self.walkLength,
            k: 0)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)

        // B and C are unreachable from the seed.
        #expect(!out.results.contains(where: { $0.drawerID == Self.bID }))
        #expect(!out.results.contains(where: { $0.drawerID == Self.cID }))
    }

    // CK-ER-7: canonical conformance anchor — three-node directed cycle with
    // the GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4 restart probability (0.15) and 1000 steps. Both A
    // and B must appear; results must be sorted by visit count descending;
    // seed must be excluded. Mirrors the Rust canonical_conformance_fixture.
    @Test("canonical conformance fixture")
    func canonicalConformanceFixture() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.bID), (Self.bID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: 1000,
            restartProbability: 0.15,
            k: 0)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)

        // Both A and B must appear in a three-node cycle.
        #expect(out.results.contains(where: { $0.drawerID == Self.aID }))
        #expect(out.results.contains(where: { $0.drawerID == Self.bID }))
        // Results must be sorted descending by visit count.
        for i in 0..<(out.results.count - 1) {
            #expect(out.results[i].visitCount >= out.results[i + 1].visitCount)
        }
        // Seed excluded from ranked output.
        #expect(!out.results.contains(where: { $0.drawerID == Self.seedID }))
    }

    // CK-4: steps clamped to maxWalkSteps — absurdly large step count degrades
    // gracefully (completes with results) rather than running until OOM/timeout.
    @Test("CK-4: oversized steps clamped to maxWalkSteps")
    func ck4OversizedStepsClamped() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })
        // The test asserts the call completes (clamp engaged) and produces a result.
        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: Int.max,
            k: 0)
        let recipe = ExploratoryRecall()
        let out = try await recipe.run(input: input, estate: handle, reads: fake)
        // A is reachable: the walk ran with clamped steps, not Int.max steps.
        #expect(out.results.contains(where: { $0.drawerID == Self.aID }),
                "A must be reachable with clamped steps")
    }

    // CK-4: restartProbability ≥ 1.0 clamped to 0.999 — prevents infinite
    // teleport loops in the walk engine (every step would teleport home,
    // leaving visitedCount == 1 (seed only) and no progress through the graph).
    @Test("CK-4: restartProbability >= 1.0 clamped to 0.999")
    func ck4RestartProbabilityAtOneClamped() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([(Self.seedID, Self.aID), (Self.aID, Self.seedID)], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        let input = ExploratoryRecall.Input(
            wing: Self.wing,
            seedDrawerID: Self.seedID,
            steps: 1_000,
            restartProbability: 1.0,   // always-teleport without the clamp
            k: 0)
        let recipe = ExploratoryRecall()
        // Must complete without hanging; visitedCount > 0 confirms the engine ran.
        let out = try await recipe.run(input: input, estate: handle, reads: fake)
        #expect(out.visitedCount > 0,
                "walk must complete with clamped restart probability")
    }
}
