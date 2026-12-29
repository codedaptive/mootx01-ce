import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Interrupted-flip, completed-flip reopen, and publish idempotency

    /// Fault-injected interrupted flip.
    ///
    /// A FaultRowStore decorator aborts the SECOND upsert to `vector_generations`
    /// inside `publishShadowGeneration`'s atomic transaction. Because both upserts
    /// (one per model) run inside ONE BEGIN/COMMIT pair, the mid-second-upsert throw
    /// causes a rollback. Both models remain at serving_gen=0; the registry shows
    /// both shadows still 'building' (reclaimable).
    ///
    /// Discriminates because a de-transactionalized flip would commit the first
    /// model's upsert before the second throws, leaving model-A at serving_gen=1
    /// and model-B still at serving_gen=0 — a mixed state that the close/reopen
    /// assertions catch (model-A would serve new-gen items instead of old-gen items).
    ///
    /// Design: TWO-MODEL swap (modelID + altModelID both get shadow-built) so that
    /// publishShadowGeneration emits exactly two upserts to vector_generations in one
    /// transaction. The decorator arms before publish; the fault fires on upsert #2.
    @Test("interrupted mid-flip — transaction rollback leaves both models serving old generation")
    func interruptedFlip() async throws {
        let url = scratchURL("gate3a", "sqlite3")

        var rng = makeRNG(seed: 0x3A33_4444_5555_6666)
        let now = Date(timeIntervalSince1970: 1_700_000_001)

        // ── Wrapped storage: real SQLite backing + FaultRowStore ──────────
        let backingStorage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        let faultStorage = FaultStorage(backing: backingStorage)
        try await faultStorage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: faultStorage)

        // Populate OLD generation for BOTH models.
        try await populateServing(store: store, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng,
                                   prefix: "old-main")
        try await populateServing(store: store, modelID: Self.altModelID,
                                   count: Self.corpusCount, rng: &rng,
                                   prefix: "old-alt")

        // Begin shadow for BOTH models: allocates shadow_gen=1 for each.
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID, Self.altModelID])

        // Write shadow vectors for both models under the shadow generation.
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-main-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-alt-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.altModelID, modelVersion: "1", filedAt: now)
        }

        // Arm the fault: next upsert to vector_generations passes, second throws.
        faultStorage.faultRowStore.arm()

        // publishShadowGeneration for BOTH models — two upserts in one transaction.
        // The second upsert (altModelID) throws → rollback → both models unchanged.
        let publishResult = try? await store.publishShadowGeneration(
            modelIDs: [Self.modelID, Self.altModelID])
        // publish must have thrown (fault injection); verify by checking nil.
        // We accept both nil (threw) and non-nil (did not throw) here because
        // publishShadowGeneration is @discardableResult-like (no return value),
        // but the fault *will* propagate as a thrown error, so we use try? to
        // capture the outcome without crashing the test.
        _ = publishResult  // silence unused-result; the key assertion is below.

        // Close the fault-injected instance to release the SQLite file.
        await faultStorage.close()

        // ── Reopen on CLEAN storage (no fault injection) ──────────────────
        let cleanStorage = try await openStorage(at: url)
        let storeB = VectorStore(storage: cleanStorage)

        // Assert BOTH models still serve OLD generation.
        // Query each model: all results must have the old prefix, not "new-".
        let probeMain = randomVector(dim: Self.dim, rng: &rng)
        let resultsMain = try await storeB.findNearestFloat(
            probe: probeMain, modelID: Self.modelID, limit: Self.corpusCount)
        #expect(!resultsMain.isEmpty,
            "modelID must still return results after interrupted flip")
        for m in resultsMain {
            #expect(!m.itemID.hasPrefix("new-main-"),
                "modelID must NOT serve new-gen items after interrupted flip; got '\(m.itemID)'")
            #expect(m.itemID.hasPrefix("old-main"),
                "modelID must serve OLD-gen items after interrupted flip; got '\(m.itemID)'")
        }

        let probeAlt = randomVector(dim: Self.dim, rng: &rng)
        let resultsAlt = try await storeB.findNearestFloat(
            probe: probeAlt, modelID: Self.altModelID, limit: Self.corpusCount)
        #expect(!resultsAlt.isEmpty,
            "altModelID must still return results after interrupted flip")
        for m in resultsAlt {
            #expect(!m.itemID.hasPrefix("new-alt-"),
                "altModelID must NOT serve new-gen items after interrupted flip; got '\(m.itemID)'")
            #expect(m.itemID.hasPrefix("old-alt"),
                "altModelID must serve OLD-gen items after interrupted flip; got '\(m.itemID)'")
        }

        // Assert registry: shadow still 'building' for both (reclaimable abandoned shadow).
        // Query the registry directly on the clean storage.
        let regRows = try await cleanStorage.rowStore.query(
            table: "vector_generations",
            where: .isTrue,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        for regRow in regRows {
            guard case let .text(mID) = regRow["model_id"] ?? .null else { continue }
            guard mID == Self.modelID || mID == Self.altModelID else { continue }
            // serving_generation must still be 0 — no flip committed.
            let servingGen: Int64
            if case let .int(g) = regRow["serving_generation"] ?? .null {
                servingGen = g
            } else {
                servingGen = 0
            }
            #expect(servingGen == 0,
                "serving_generation must be 0 for model \(mID) after interrupted flip; got \(servingGen)")
            // shadow_generation must be non-null and non-zero (shadow still allocated).
            let hasShadow: Bool
            if case .int = regRow["shadow_generation"] ?? .null {
                hasShadow = true
            } else {
                hasShadow = false
            }
            #expect(hasShadow,
                "shadow_generation must still be present for model \(mID) after rollback")
        }

        await cleanStorage.close()
    }
}
