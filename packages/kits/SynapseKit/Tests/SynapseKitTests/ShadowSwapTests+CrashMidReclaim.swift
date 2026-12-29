import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Crash mid-reclaim → TRUE resumability test

    /// True resumability using batchLimit.
    ///
    /// A batchLimit capped below the superseded-row count manufactures a
    /// partial-reclaim state. A close+reopen simulates a mid-reclaim kill.
    /// The second pass (unbounded) must delete the REMAINDER (count2 > 0).
    /// A third pass asserts idempotency (0 deletions).
    ///
    /// This gate is discriminated by:
    ///   - removing the batch-limit SELECT+IN pattern → DELETE removes all rows
    ///     on the first pass → count2 == 0 (not > 0) → gate FAILS
    ///   - de-transactionalizing the flip → doesn't affect this gate (flip is
    ///     already committed before reclaim; the gate owns the reclaim path)
    @Test("crash mid-reclaim — second pass deletes the remainder (count2 > 0), third pass is no-op")
    func crashMidReclaim() async throws {
        let url = scratchURL("gate4", "sqlite3")

        var rng = makeRNG(seed: 0x4444_5555_6666_7777)
        let now = Date(timeIntervalSince1970: 1_700_000_001)

        // ── Setup: populate serving, shadow-swap, publish ─────────────────
        let storageA = try await openStorage(at: url)
        let storeA = VectorStore(storage: storageA)
        try await populateServing(store: storeA, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng)
        // corpusCount=12 serving rows → 12 superseded rows after publish.

        try await storeA.beginShadowGeneration(modelIDs: [Self.modelID])
        var newCorpus: [(id: String, v: [Float])] = []
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            newCorpus.append((id: "new-\(i)", v: v))
            try await storeA.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        try await storeA.publishShadowGeneration(modelIDs: [Self.modelID])
        // After publish: 12 superseded rows (serving_gen was 0, now 1).
        // Registry: shadow_generation=NULL, shadow_state='pending-reclaim'.

        // ── First pass: capped below superseded row count ─────────────────
        // batchLimit=5 < corpusCount=12 → leaves 7+ rows and registry intact.
        let batchCap = 5
        let summary1 = try await storeA.reclaimSupersededGenerations(batchLimit: batchCap)
        let count1 = summary1[Self.modelID] ?? 0
        #expect(count1 == batchCap,
            "first capped pass must delete exactly batchLimit=\(batchCap) rows; got \(count1)")

        // Registry must still show 'pending-reclaim' (bounded pass doesn't clear it).
        let regAfterFirstPass = try await storageA.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"),
                       .text(Self.modelID)),
            orderBy: [], limit: nil, offset: nil)
        if let regRow = regAfterFirstPass.first {
            let stateVal = regRow["shadow_state"] ?? .null
            if case let .text(state) = stateVal {
                #expect(state == "pending-reclaim",
                    "registry must remain 'pending-reclaim' after bounded first pass; got '\(state)'")
            } else {
                Issue.record("shadow_state must be a text value after bounded pass; got \(stateVal)")
            }
        }

        // Superseded rows must remain (>0) — bounded pass is NOT complete.
        let supersededAfterFirst = try await storageA.rowStore.count(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text(Self.modelID)),
                .not(.eq(Column(table: "vectors", name: "generation"), .int(1)))
            ])
        )
        #expect(supersededAfterFirst > 0,
            "superseded rows must remain after bounded first pass (\(supersededAfterFirst) remaining)")

        // ── Close: simulate mid-reclaim kill ─────────────────────────────
        await storageA.close()

        // ── Reopen on clean storage ───────────────────────────────────────
        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB)

        // Queries on reopen must still return correct results.
        let probe = newCorpus[0].v
        let resultsAfterKill = try await storeB.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 3)
        #expect(resultsAfterKill.first?.itemID == "new-0",
            "nearest to new-0 must still be new-0 after kill+reopen; got \(String(describing: resultsAfterKill.first?.itemID))")

        // ── Second pass: unbounded → deletes the remainder ────────────────
        let summary2 = try await storeB.reclaimSupersededGenerations(batchLimit: nil)
        let count2 = summary2[Self.modelID] ?? 0
        #expect(count2 > 0,
            "second unbounded pass must delete the remaining superseded rows (count2 > 0); got \(count2)")

        // Zero superseded rows must survive after the second pass.
        let supersededAfterSecond = try await storageB.rowStore.count(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text(Self.modelID)),
                .not(.eq(Column(table: "vectors", name: "generation"), .int(1)))
            ])
        )
        #expect(supersededAfterSecond == 0,
            "zero superseded rows must survive after second unbounded pass; got \(supersededAfterSecond)")

        // Registry must be cleared after the unbounded pass.
        let regAfterSecond = try await storageB.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"),
                       .text(Self.modelID)),
            orderBy: [], limit: nil, offset: nil)
        if let regRow = regAfterSecond.first {
            switch regRow["shadow_state"] ?? .null {
            case .null:
                break  // Correct: cleared.
            case let .text(state):
                #expect(state != "pending-reclaim",
                    "shadow_state must be NULL after unbounded pass; got '\(state)'")
            default:
                Issue.record("shadow_state has unexpected type after second pass")
            }
        }

        // Queries remain correct after second pass.
        let resultsAfterSecond = try await storeB.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 3)
        #expect(resultsAfterSecond.first?.itemID == "new-0",
            "nearest to new-0 must still be new-0 after second unbounded pass")

        // ── Third pass (idempotency): separate honest assertion ────────────
        // Named separately to avoid impersonating the resumability case.
        // Zero rows remain to delete; summary must be empty or count = 0.
        let summary3 = try await storeB.reclaimSupersededGenerations(batchLimit: nil)
        let count3 = summary3.values.reduce(0, +)
        #expect(count3 == 0,
            "idempotency: third pass must delete 0 rows (all already reclaimed); got \(count3)")

        await storageB.close()
    }
}
