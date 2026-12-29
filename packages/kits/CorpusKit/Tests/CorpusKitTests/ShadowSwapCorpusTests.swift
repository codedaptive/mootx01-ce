// ShadowSwapCorpusTests.swift
//
// Tests for the shadow-swap reindex path wired into CorpusContentEngine:
//
//   - Two consecutive reindex passes on a corpus with a trainable RI slot:
//       (a) first reindex trains, writes gen-1 vectors, publishes serving_gen=1;
//       (b) second reindex writes gen-2 vectors, publishes serving_gen=2, and
//           leaves the 3 gen-1 rows on-disk as pending-reclaim (total = 6 rows).
//
//       Why two passes: indexContent skips RI vectors while the slot is still
//       "untrained" in the engine's internal state (it has no persisted basis
//       blob yet). The first reindex trains the basis and writes gen-1 vectors;
//       the second reindex performs the full superseded-generation cycle.
//
//   - Recall unchanged at engine level: the same BM25 query before and after
//       reindex returns the same item set. The swap replaces vectors without
//       losing indexed content.
//
//   - Reindex failure path: when the content source throws mid-iteration on
//       the second reindex attempt (after beginShadowGeneration but before
//       the publish transaction), the error propagates and the already-published
//       generation keeps serving (serving_generation stays at its current value).
//
// Storage: on-disk SQLite via makeScratchStorage() — the same backend
// production uses. InMemoryStorage hides SQLite-round-trip decode bugs and
// is not used here (see CorpusKitTestSupport/makeScratchStorage.swift comment).

import Testing
import Foundation
import SynapseKit
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Suite

@Suite("ShadowSwap CorpusContentEngine — c1 generation advance, c2 recall stable, c3 failure path",
       .serialized, .scratchDirectory)
struct ShadowSwapCorpusTests {

    @Test("bounded reindex refuses cap+1 before training and retains serving generation")
    func boundedReindexRetainsServingGeneration() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = SimpleContentSource()
        for index in 1...3 {
            await source.put(id: "bounded-\(index)", text: "bounded term\(index)")
        }
        let engine = try await Self.makeRIEngine(storage: storage, source: source)
        let now = Date(timeIntervalSinceReferenceDate: 21_000_000)
        try await engine.reindex(now: now)
        let before = try await Self.servingGeneration(storage: storage, modelID: "random-indexing-v1")

        let report = try await engine.reindex(
            now: now, budget: RetrainingBudget(maxDocuments: 2, maxSweeps: 30))
        #expect(report.completedModelIDs.isEmpty)
        #expect(report.skippedModelIDs["random-indexing-v1"] ==
            .documentLimit(actual: 3, limit: 2))
        #expect(await source.lastRequestedLimit == 3)
        #expect(try await Self.servingGeneration(storage: storage, modelID: "random-indexing-v1") == before)
        #expect(try await Self.vectorRowCount(storage: storage, modelID: "random-indexing-v1") == 3 * Self.vectorLanesPerItem)
    }

    /// SPEC B-23; twin: rust/tests/shadow_swap_corpus_tests/failures.rs bounded_reindex_expired_and_inflight_cancellation_preserve_serving_basis.
    @Test(arguments: [false, true])
    func boundedReindexExpiredAndInflightCancellationPreserveServingBasis(cancelDuringRead: Bool) async throws {
        let estate = ShadowGuardEstate(name: "bounded-cancellation")
        let storage = try await runBlockingTestWork { try estate.open() }
        let source = SimpleContentSource()
        await source.put(id: "a", text: "birthday birthday March family")
        await source.put(id: "b", text: "travel train travel")
        await source.put(id: "c", text: "work acme work")
        let engine = try await Self.makeRIEngine(storage: storage, source: source)
        let now = Date(timeIntervalSince1970: 1_000)
        let model = "random-indexing-v1"
        try await engine.reindex(now: now)
        let generation = try await Self.servingGeneration(storage: storage, modelID: model)
        let basis = try #require(await BasisStore(storage: storage).load(modelID: model, modelVersion: "1.1.0")?.basis)
        let rows = try await storage.rowStore.query(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"), .text(model)), orderBy: [], limit: nil, offset: nil).map(\.values)
        #expect(rows.count == 3 * Self.vectorLanesPerItem)
        await source.put(id: "a", text: "replacement telescope galaxy orbit")
        if cancelDuringRead { await source.cancelOnNextFetch() }
        let budget = RetrainingBudget(maxDocuments: 10, maxSweeps: 30,
            deadline: cancelDuringRead ? nil : ContinuousClock.now.advanced(by: .seconds(-1)))
        let task = Task { try await engine.reindex(now: now, budget: budget) }
        let report = try await task.value
        #expect(report.completedModelIDs.isEmpty)
        #expect(report.skippedModelIDs[model] == (cancelDuringRead ? .cancelled : .deadlineExceeded))
        #expect(try await Self.servingGeneration(storage: storage, modelID: model) == generation)
        #expect(try await BasisStore(storage: storage).load(modelID: model, modelVersion: "1.1.0")?.basis == basis)
        let after = try await storage.rowStore.query(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"), .text(model)), orderBy: [], limit: nil, offset: nil).map(\.values)
        #expect(after.count == rows.count)
        #expect(rows.allSatisfy { after.contains($0) })
        await storage.close()
        let reopened = try await runBlockingTestWork { try estate.open() }
        _ = try await Self.makeRIEngine(storage: reopened, source: source)
        #expect(try await Self.servingGeneration(storage: reopened, modelID: model) == generation)
        #expect(try await BasisStore(storage: reopened).load(modelID: model, modelVersion: "1.1.0")?.basis == basis)
        let reloaded = try await reopened.rowStore.query(table: "vectors", where: .eq(
            Column(table: "vectors", name: "model_id"), .text(model)), orderBy: [], limit: nil, offset: nil).map(\.values)
        #expect(reloaded.count == rows.count)
        #expect(rows.allSatisfy { reloaded.contains($0) })
        await reopened.close()
    }

}
