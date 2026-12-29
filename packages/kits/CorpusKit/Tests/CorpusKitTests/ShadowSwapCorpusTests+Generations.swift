// ShadowSwapCorpusTests: generations tests. The suite and its traits are declared in ShadowSwapCorpusTests.swift.

import Testing
import Foundation
import SynapseKit
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension ShadowSwapCorpusTests {
    // ── serving_generation advances across two reindex passes ─────────
    /// Two consecutive reindex passes on a corpus with a trainable RI slot:
    ///
    /// Pass 1 (first reindex): The engine has no persisted basis yet, so
    /// indexContent would have skipped RI vectors. reindex trains the basis
    /// (force=true), opens a shadow at gen 1, writes 3 vectors, and publishes.
    /// Result: serving_gen=1, vectorRows=3 (all serving; no prior gen-0 RI
    /// rows to mark pending-reclaim, since indexContent never wrote them).
    ///
    /// Pass 2 (second reindex): The basis is now persisted. reindex opens a
    /// shadow at gen 2, writes 3 new vectors, and publishes. The 3 gen-1
    /// rows are marked pending-reclaim. Total rows = 6 (3 pending + 3 serving).
    ///
    /// This is the canonical superseded-generation cycle verified against the
    /// actual SQLite backend.
    @Test("c1 two reindex passes: serving_generation advances and pending-reclaim rows accumulate")
    func c1_twoReindexPassesAdvanceGenerationAndLeaveReclaimRows() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = SimpleContentSource()
        await source.put(id: "item-1", text: "brown fox")
        await source.put(id: "item-2", text: "machine learning")
        await source.put(id: "item-3", text: "household pets")

        let engine = try await Self.makeRIEngine(storage: storage, source: source)
        let modelID = "random-indexing-v1"
        let now = Date(timeIntervalSinceReferenceDate: 22_000_000)

        // ── Pass 1: first shadow swap — trains basis, writes gen-1 vectors ──
        try await engine.reindex(now: now)

        let gen1 = try await Self.servingGeneration(storage: storage, modelID: modelID)
        #expect(gen1 == 1,
            "c1 pass1: serving_generation must be 1 after first reindex (shadow gen 1 published)")

        // In standalone mode the RI slot writes a binary row (vectorIndex=0) per
        // item, plus a float row (vectorIndex=1) via the whole-record float lane.
        // No prior gen-0 RI rows existed (indexContent skips untrained slots), so
        // every row is serving gen-1 with nothing pending-reclaim.
        let rows1 = try await Self.vectorRowCount(storage: storage, modelID: modelID)
        #expect(rows1 == 3 * Self.vectorLanesPerItem,
            "c1 pass1: gen-1 serving rows (\(Self.vectorLanesPerItem) lane(s) × 3 items); no prior RI rows to pend-reclaim")

        // ── Pass 2: second shadow swap — gen-1 rows become pending-reclaim ──
        try await engine.reindex(now: now)

        let gen2 = try await Self.servingGeneration(storage: storage, modelID: modelID)
        #expect(gen2 == 2,
            "c1 pass2: serving_generation must be 2 after second reindex")

        // gen-1 rows marked pending-reclaim + gen-2 serving rows = twice pass 1.
        let rows2 = try await Self.vectorRowCount(storage: storage, modelID: modelID)
        #expect(rows2 == 6 * Self.vectorLanesPerItem,
            "c1 pass2: total rows — gen-1 pending-reclaim + gen-2 serving")
    }

    // ── BM25 recall stable across reindex ────────────────────────────
    /// BM25 lexical recall is unaffected by the shadow swap. The same query
    /// that finds items before reindex must find the same items after. The
    /// swap replaces vector representations only — the inverted index is
    /// rebuilt from the same text, so BM25 scores and coverage are
    /// unchanged.
    @Test("c2 BM25 recall returns the same item set before and after reindex")
    func c2_recallUnchangedAfterReindex() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = SimpleContentSource()
        await source.put(id: "recall-a", text: "brown fox")
        await source.put(id: "recall-b", text: "lazy dog")

        let engine = try await Self.makeRIEngine(storage: storage, source: source)
        let now = Date(timeIntervalSinceReferenceDate: 23_000_000)

        for id in ["recall-a", "recall-b"] {
            try await engine.indexContent(id: id, now: now)
        }

        // Recall before reindex: BM25 is populated by indexContent.
        let before = try await engine.recall("fox", limit: 10, now: now)
        let idsBefore = Set(before.map(\.id))
        #expect(idsBefore.contains("recall-a"),
            "c2: 'fox' must find recall-a before reindex (BM25 in place)")

        // Run the shadow swap.
        try await engine.reindex(now: now)

        // Recall after reindex — BM25 is rebuilt from the same text; must find the same items.
        let after = try await engine.recall("fox", limit: 10, now: now)
        let idsAfter = Set(after.map(\.id))
        #expect(idsAfter == idsBefore,
            "c2: BM25 recall set must be identical before and after the shadow swap reindex")
    }

    // ── failure during reindex leaves prior generation serving ────────
    /// After one successful reindex (serving_gen=1), arming the source to
    /// throw causes the second reindex to fail after beginShadowGeneration
    /// but before the publish transaction. The error propagates and the
    /// serving_generation remains at 1 — the old generation is intact.
    ///
    /// This verifies that the publish transaction is the only commit point:
    /// a failure between beginShadowGeneration and publish leaves the estate
    /// in a safe state (old serving rows unaffected).
    @Test("c3 reindex failure leaves serving_generation at prior value (old generation still serves)")
    func c3_reindexFailureLeavesOldGenerationServing() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = SimpleContentSource()
        await source.put(id: "stable-1", text: "universe expanding")
        await source.put(id: "stable-2", text: "holes spacetime")

        let engine = try await Self.makeRIEngine(storage: storage, source: source)
        let modelID = "random-indexing-v1"
        let now = Date(timeIntervalSinceReferenceDate: 24_000_000)

        // First reindex succeeds — establishes serving_gen=1.
        try await engine.reindex(now: now)
        let genAfterFirst = try await Self.servingGeneration(storage: storage, modelID: modelID)
        #expect(genAfterFirst == 1, "c3: serving_generation is 1 after first successful reindex")

        // Arm the source to throw when the engine fetches records during the
        // second reindex iteration (after beginShadowGeneration, before publish).
        await source.throwOnNextFetch()

        // Second reindex must propagate the error from the source.
        await #expect(throws: (any Error).self) {
            try await engine.reindex(now: now)
        }

        // serving_generation must remain 1 — the prior generation is intact.
        let genAfterFail = try await Self.servingGeneration(storage: storage, modelID: modelID)
        #expect(genAfterFail == 1,
            "c3: serving_generation must remain 1 when the second reindex fails before it publishes")
    }
}
