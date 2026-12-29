import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - generation-tag discrimination across all read paths

    /// Exercises every read path while a shadow is in flight and asserts that
    /// every returned VectorMatch carries `.generation == G` (the serving gen),
    /// never the shadow generation.  Also verifies that shadow-only items are
    /// completely invisible to `findByKeyword` and `recentItemIDs`.
    ///
    /// The test fails if any of the following guards is absent:
    ///  - the disk float scan (_floatScanFromTable) must exclude shadow rows
    ///  - findByKeyword must not surface shadow-only item IDs
    ///  - recentItemIDs must not surface shadow-only item IDs
    ///  - VectorMatch.generation must carry the serving generation
    @Test("all read paths return serving-gen results during shadow build")
    func allReadPathsServingGenOnly() async throws {
        // diskBacked storage: forces findNearestFloat to use _floatScanFromTable.
        // Default makeScratchStorage uses ramResident, so we override.
        let diskURL = scratchURL("g1upg-disk", "sqlite3")
        let storageDisk = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: diskURL, busyTimeout: 5.0),
            residencyHint: .diskBacked
        ))
        try await storageDisk.open(schema: VectorStore.schemaDeclaration)
        let storeD = VectorStore(storage: storageDisk)

        var rng = makeRNG(seed: 0xA1B2_C3D4_E5F6_0001)
        let now = Date(timeIntervalSince1970: 1_710_000_000)
        let servingCount = 8
        let servingGen: Int64 = 0  // Baseline: no swap has run yet, gen is 0.

        // Populate serving corpus (gen 0).
        var servingCorpus: [(id: String, v: [Float])] = []
        for i in 0..<servingCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            let id = "serving-\(i)"
            servingCorpus.append((id: id, v: v))
            try await storeD.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Begin shadow (gen 1) and write ONE shadow-only item that has a unique
        // ID marker. This item MUST be invisible to all serving read paths.
        _ = try await storeD.beginShadowGeneration(modelIDs: [Self.modelID])
        let shadowOnlyID = "shadow-only-item-9999"
        try await storeD.addPayload(
            itemID: shadowOnlyID, vectorIndex: 0,
            payload: VectorPayload(floats: randomVector(dim: Self.dim, rng: &rng)),
            modelID: Self.modelID, modelVersion: "1",
            filedAt: now.addingTimeInterval(1)  // newer timestamp than serving rows
        )

        // ── diskBacked path: findNearestFloat (exercises _floatScanFromTable) ──
        let probe = servingCorpus[0].v
        let nearestDisk = try await storeD.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: servingCount)
        #expect(!nearestDisk.isEmpty,
            "diskBacked findNearestFloat must return results during shadow build")
        for m in nearestDisk {
            #expect(m.generation == servingGen,
                "diskBacked findNearestFloat match '\(m.itemID)' must carry generation \(servingGen), got \(m.generation)")
            #expect(m.itemID != shadowOnlyID,
                "shadow-only item must not appear in diskBacked float results")
        }

        // ── diskBacked path: findFarthestFloat ──
        let farthestDisk = try await storeD.findFarthestFloat(
            probe: probe, modelID: Self.modelID, limit: servingCount)
        for m in farthestDisk {
            #expect(m.generation == servingGen,
                "diskBacked findFarthestFloat match '\(m.itemID)' must carry generation \(servingGen), got \(m.generation)")
            #expect(m.itemID != shadowOnlyID,
                "shadow-only item must not appear in diskBacked farthest results")
        }

        // ── ramResident path: findNearestFloat (exercises _findNearestFloatCached) ──
        // Use a separate on-disk store with ramResident hint (the default).
        let ramURL = scratchURL("g1upg-ram", "sqlite3")
        let storageRAM = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: ramURL, busyTimeout: 5.0),
            residencyHint: .ramResident
        ))
        try await storageRAM.open(schema: VectorStore.schemaDeclaration)
        let storeR = VectorStore(storage: storageRAM)
        var rngR = makeRNG(seed: 0xA1B2_C3D4_E5F6_0002)
        for i in 0..<servingCount {
            let v = randomVector(dim: Self.dim, rng: &rngR)
            try await storeR.addPayload(
                itemID: "serving-r-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }
        _ = try await storeR.beginShadowGeneration(modelIDs: [Self.modelID])
        let shadowOnlyRAM = "shadow-only-r-9999"
        try await storeR.addPayload(
            itemID: shadowOnlyRAM, vectorIndex: 0,
            payload: VectorPayload(floats: randomVector(dim: Self.dim, rng: &rngR)),
            modelID: Self.modelID, modelVersion: "1",
            filedAt: now.addingTimeInterval(1)
        )
        let probeR = randomVector(dim: Self.dim, rng: &rngR)
        let nearestRAM = try await storeR.findNearestFloat(
            probe: probeR, modelID: Self.modelID, limit: servingCount)
        #expect(!nearestRAM.isEmpty,
            "ramResident findNearestFloat must return results during shadow build")
        for m in nearestRAM {
            #expect(m.generation == servingGen,
                "ramResident findNearestFloat match '\(m.itemID)' must carry generation \(servingGen), got \(m.generation)")
            #expect(m.itemID != shadowOnlyRAM,
                "shadow-only item must not appear in ramResident float results")
        }

        // ── findByKeyword: shadow-only item must be invisible ──
        // "9999" only appears in the shadow-only item's ID; serving items use "serving-".
        let kwShadow = try await storeD.findByKeyword("9999", limit: 100)
        #expect(!kwShadow.contains(shadowOnlyID),
            "findByKeyword must NOT surface shadow-only item '\(shadowOnlyID)'")
        // "serving-" matches all serving items; must return results.
        let kwServing = try await storeD.findByKeyword("serving-", limit: 100)
        #expect(!kwServing.isEmpty,
            "findByKeyword must surface serving items during shadow build")
        for id in kwServing {
            #expect(!id.hasPrefix("shadow-"),
                "findByKeyword must not return shadow-prefixed ids, got '\(id)'")
        }

        // ── recentItemIDs: shadow-only item must be invisible ──
        let recentIDs = try await storeD.recentItemIDs(limit: 100)
        #expect(!recentIDs.contains(shadowOnlyID),
            "recentItemIDs must NOT surface shadow-only item '\(shadowOnlyID)'")
        for id in recentIDs {
            #expect(!id.hasPrefix("shadow-only-"),
                "recentItemIDs must not return shadow-only ids, got '\(id)'")
        }
    }
}
