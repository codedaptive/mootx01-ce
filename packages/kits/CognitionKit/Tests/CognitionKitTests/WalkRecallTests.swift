// WalkRecallTests.swift
//
// Tests for the WalkRecall escalation-ladder recipe.
//
// Three gate tests:
//   CK-WR-2: ladder escalates when Stage 1 returns empty (no hits).
//   CK-WR-3: recipe is deterministic given a fixed `now`.
//   CK-WR-5: ladder escalates when Stage 1 has rows but is not confident.
//
// Four stop-criterion unit tests:
//   CK-WR-SC-1: empty score list → not confident (escalate).
//   CK-WR-SC-2: single score → confident (stop).
//   CK-WR-SC-3: high topGap → confident (stop).
//   CK-WR-SC-4: low topGap (below threshold) → not confident (escalate).
//
// The gate tests run the ladder on scripted GeniusLocusKit reads
// (RecipeEstateReadsFake) and an unopened kit: Stage 1's hybrid recall is the
// shaped recipe's `hybridRecallHook`. Nothing here emits telemetry, so no test
// holds the cognition lock.
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("WalkRecallTests")
struct WalkRecallTests {

    // MARK: - Estate fixture

    /// The drawers `capture` files for `contents` into the "ledger" room, one
    /// second apart in input order.
    private func ledger(_ contents: [String]) -> [LocusKit.Drawer] {
        let filed = Date(timeIntervalSinceReferenceDate: 1_000_000)
        return contents.enumerated().map { index, content in
            makeTestDrawer(content: content, parentNodeId: "ledger-node",
                           filedAt: filed.addingTimeInterval(Double(index)))
        }
    }

    /// Runs the ladder over an estate holding `rows` indexed in BM25 and
    /// vectors. Stage 1's hybrid recall is `fakeHybridRecall` with the
    /// indexed scoring. Stage 2's coarse grab is `fakeUnionBestResult`,
    /// whose `.bitmapOnly` frame gives body-free hits; the estate holds no
    /// provisioned tuning, and `hydrate` returns the bodies of the ids asked.
    private func walk(
        _ rows: [LocusKit.Drawer], query: String, limit: Int, now: Date
    ) async throws -> WalkRecallOutcome {
        try await WalkRecall.run(
            reads: await estateReads(rows), kit: GeniusLocusKit(), shaped: shapedRecall(rows),
            handle: makeTestHandle(), query: query, filter: .unconfirmed, limit: limit, now: now)
    }

    /// The scripted reads `walk` runs the ladder on.
    private func estateReads(_ rows: [LocusKit.Drawer]) async -> RecipeEstateReadsFake {
        let reads = RecipeEstateReadsFake()
        await reads.scriptRecallRequest { _, request in fakeUnionBestResult(rows, request, scoring: .indexed) }
        await reads.scriptProvisionedRecallTuning { _ in .default }
        await reads.scriptHydrate { _, ids in
            Dictionary(uniqueKeysWithValues: rows.filter { ids.contains($0.id) }.map { ($0.id, $0.content) })
        }
        await scriptRoomNames(reads, rooms: ["ledger-node": "ledger"], wing: "w")
        return reads
    }

    /// The Stage 1 shaped recipe `walk` runs, its hybrid recall over `rows`.
    private func shapedRecall(_ rows: [LocusKit.Drawer]) -> ShapedRecall {
        var shaped = ShapedRecall()
        shaped.hybridRecallHook = fakeHybridRecall(rows, scoring: .indexed)
        return shaped
    }

    // MARK: - Stop criterion unit tests (no estate needed)

    // CK-WR-SC-1: empty score list is not confident → ladder escalates.
    @Test("isConfident: empty list is not confident")
    func stopCriterionEmpty() {
        #expect(WalkRecall.isConfident([]) == false)
    }

    // CK-WR-SC-2: single score is confident → ladder stops.
    @Test("isConfident: single result is confident")
    func stopCriterionSingle() {
        #expect(WalkRecall.isConfident([0.8]) == true)
        #expect(WalkRecall.isConfident([0.0]) == true)
    }

    // CK-WR-SC-3: high topGap (≥ 0.25) → confident.
    @Test("isConfident: high topGap stops early")
    func stopCriterionHighGap() {
        // topGap = (0.9 - 0.6) / 0.9 ≈ 0.333 ≥ 0.25 → confident.
        #expect(WalkRecall.isConfident([0.9, 0.6, 0.4]) == true)
        // topGap = (1.0 - 0.7) / 1.0 = 0.30 ≥ 0.25 → confident.
        #expect(WalkRecall.isConfident([1.0, 0.7, 0.5]) == true)
        // topGap exactly at threshold: 0.25 → confident (≥, not >).
        // (0.8 - 0.6) / 0.8 = 0.25 → confident.
        #expect(WalkRecall.isConfident([0.8, 0.6]) == true)
    }

    // CK-WR-SC-4: low topGap (below 0.25) → not confident → escalate.
    @Test("isConfident: low topGap escalates to Stage 2")
    func stopCriterionLowGap() {
        // topGap = (0.8 - 0.78) / 0.8 = 0.025 < 0.25 → not confident.
        #expect(WalkRecall.isConfident([0.8, 0.78, 0.76]) == false)
        // All equal scores: topGap = 0 → not confident.
        #expect(WalkRecall.isConfident([0.5, 0.5, 0.5]) == false)
    }

    // MARK: - Integration gate tests

    // CK-WR-2: ladder escalates to Stage 2 when Stage 1 returns empty results.
    //
    // An empty estate (no memories) guarantees Stage 1 returns zero results.
    // The isConfident([]) path returns false → ladder escalates.
    // Stage 2 (PreciseRecall) also returns empty on a blank estate.
    // The outcome must be: stoppedEarly == false, stage == stage2PreciseHamming.
    @Test("CK-WR-2: escalates on empty Stage 1 result")
    func escalatesOnEmpty() async throws {
        let now = Date(timeIntervalSinceReferenceDate: 3_000_000)
        // Empty estate — no memories captured.
        let outcome = try await walk(
            [], query: "quantum entanglement in neural networks", limit: 5, now: now)

        // Empty Stage 1 → not confident → escalate.
        #expect(outcome.stoppedEarly == false, "empty Stage 1 must not stop early")
        #expect(outcome.stage == .stage2PreciseHamming, "escalation must reach Stage 2")
        // Both stages on empty estate return no matches.
        #expect(outcome.matches.isEmpty, "no matches expected on blank estate")
    }

    // CK-WR-3: recipe is deterministic given a fixed `now`.
    //
    // Two runs with the same query, same estate, and same `now` must return
    // identical outcomes: same stage, same stoppedEarly, same match ids in order.
    @Test("CK-WR-3: deterministic given fixed now")
    func deterministic() async throws {
        let now = Date(timeIntervalSinceReferenceDate: 4_000_000)
        let rows = ledger([
            "Hyperparameter tuning with Bayesian optimization.",
            "Gradient descent convergence in sparse networks.",
            "Learning rate schedules for transformer fine-tuning.",
        ])

        let run1 = try await walk(rows, query: "learning rate optimization", limit: 3, now: now)
        let run2 = try await walk(rows, query: "learning rate optimization", limit: 3, now: now)

        // Stage and stoppedEarly must be identical.
        #expect(run1.stage == run2.stage)
        #expect(run1.stoppedEarly == run2.stoppedEarly)
        // Match ids in rank order must be identical.
        let ids1 = run1.matches.map { $0.id }
        let ids2 = run2.matches.map { $0.id }
        #expect(ids1 == ids2, "match ordering must be bit-reproducible")
    }

    // CK-WR-5: Stage 1 returns rows but is not confident, so the ladder
    // escalates and returns Stage 2's rows. The Rust twin is
    // `walk_recall_escalates_when_stage1_rows_are_not_confident` (walk_recall/tests.rs),
    // with the same contents, query and limit on a live in-memory estate.
    //
    // Stage 1 scores rank r as 1 / (61 + r) (SessionHybridFusion, no window or
    // speaker boost here), so with three rows topGap = (1/61 - 1/62) / (1/61)
    // = 1/62 ≈ 0.016 < 0.25: not confident.
    @Test("CK-WR-5: escalates to Stage 2 when Stage 1 rows are not confident")
    func walkRecallEscalatesWhenStage1RowsAreNotConfident() async throws {
        let now = Date(timeIntervalSinceReferenceDate: 5_000_000)
        let query = "learning rate optimization"
        let rows = ledger([
            "Hyperparameter tuning with Bayesian optimization.",
            "Gradient descent convergence in sparse networks.",
            "Learning rate schedules for transformer fine-tuning.",
        ])
        let reads = await estateReads(rows)
        let handle = makeTestHandle()

        // Premise: Stage 1 alone has at least two rows and is not confident.
        let stage1 = try await shapedRecall(rows).run(
            input: .init(query: query, preset: WalkRecall.stage1Preset, filter: .unconfirmed,
                         limit: WalkRecall.stage1Pool, now: now),
            estate: handle, reads: reads, kit: GeniusLocusKit())
        try #require(stage1.matches.count >= 2)
        try #require(!WalkRecall.isConfident(stage1.matches.map(\.score)))

        let outcome = try await WalkRecall.run(
            reads: reads, kit: GeniusLocusKit(), shaped: shapedRecall(rows), handle: handle,
            query: query, filter: .unconfirmed, limit: 3, now: now)
        let stage2 = try await PreciseRecall.run(
            reads: reads, handle: handle, query: query, filter: .unconfirmed, limit: 3,
            pool: PreciseRecall.defaultPool, composition: WalkRecall.stage2Composition, now: now)

        #expect(outcome.stage == .stage2PreciseHamming)
        #expect(outcome.stoppedEarly == false)
        #expect(!stage2.isEmpty)
        #expect(outcome.matches.map(\.id) == stage2.map(\.id))
        #expect(outcome.matches.map(\.room) == stage2.map(\.room))
        #expect(outcome.matches.map(\.content) == stage2.map(\.content))
        #expect(outcome.matches.map(\.score) == stage2.map(\.score))
        #expect(outcome.matches.allSatisfy { $0.stage == .stage2PreciseHamming })
        // The returned rows are Stage 2's, not Stage 1's: the scores differ.
        #expect(outcome.matches.map(\.score) != Array(stage1.matches.prefix(3)).map(\.score))
    }

    // MARK: - Catalog registration

    // CK-WR-4: walk_recall is registered in RecipeCatalog.
    @Test("CK-WR-4: walk_recall appears in RecipeCatalog")
    func catalogRegistration() {
        let descriptor = RecipeCatalog.descriptor(named: "walk_recall")
        #expect(descriptor != nil, "walk_recall must be in RecipeCatalog.all")
        #expect(descriptor?.version == "1.0.0")
    }
}
