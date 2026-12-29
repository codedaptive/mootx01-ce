// ShadowSwapTests+FlipRollback.swift: registry reads and binary indexes during a flip that rolls back.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Registry reads that overlap a flip or a reclaim

    /// The SQLite connection is shared, so a registry read made while the
    /// flip's transaction is open sees the uncommitted flip. The flip then
    /// rolls back; the store must not keep the value that read returned, nor
    /// any index built from it.
    ///
    /// Inside the flip the hook reads the serving generation, then queries
    /// each model on both lanes: the binary query builds the unbuilt binary
    /// index and the float query builds the float index, both from the
    /// uncommitted generation. After the rollback both lanes must serve
    /// generation 0 again.
    ///
    /// Falsification: marking the binary index built regardless of the flip,
    /// or caching the float index built inside it, serves `new-*` rows after
    /// the rollback.
    @Test("a serving generation read during a flip that rolls back is not cached, nor any index built from it")
    func rolledBackFlipLeavesNoCachedGeneration() async throws {
        let storage = try await openFaultStorage("flip-rollback-cache")
        let models = [Self.modelID, Self.altModelID]
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0x15AB_0001_0002_0003)
        let builder = VectorStore(storage: storage)
        func addBinary(_ id: String, _ model: String, _ rng: inout SplitMix64SS) async throws {
            try await builder.addPayload(itemID: id, vectorIndex: 0, payload: VectorPayload(engram: randomEngram(rng: &rng)),
                                         modelID: model, modelVersion: "1", filedAt: now)
        }
        for model in models {
            try await populateServing(store: builder, modelID: model, count: 4, rng: &rng, prefix: "old-\(model)")
            for i in 0..<4 { try await addBinary("old-\(model)-bin-\(i)", model, &rng) }
        }
        _ = try await builder.beginShadowGeneration(modelIDs: models)
        for model in models {
            try await populateServing(store: builder, modelID: model, count: 4, rng: &rng, prefix: "new-\(model)")
            for i in 0..<4 { try await addBinary("new-\(model)-bin-\(i)", model, &rng) }
        }

        let floatProbe = randomVector(dim: Self.dim, rng: &rng)
        let binaryProbe = randomEngram(rng: &rng)
        // Opened after the begin, so its registry caches start empty, its
        // binary index is unbuilt and it holds no float index: every read
        // during the flip goes to the table.
        let store = VectorStore(storage: storage)
        let seen = GenerationLog()
        let duringFlip = MatchLog()
        storage.faultRowStore.onFault { [store] in
            for model in models { await seen.append(try await store.servingGeneration(for: model)) }
            for model in models {
                await duringFlip.append(try await store.findNearest(probe: binaryProbe, modelID: model, limit: 8))
                await duringFlip.append(try await store.findNearestFloat(probe: floatProbe, modelID: model, limit: 8))
            }
        }
        storage.faultRowStore.arm()
        await #expect(throws: (any Error).self) {
            try await store.publishShadowGeneration(modelIDs: models)
        }
        let readDuringFlip = await seen.values
        #expect(readDuringFlip.contains(1), "the read during the flip must see the uncommitted flip; got \(readDuringFlip)")
        let during = await duringFlip.matches.map(\.itemID)
        #expect(during.contains { $0.hasPrefix("new-") && $0.contains("-bin-") },
                "the binary queries during the flip must see the uncommitted generation; got \(during)")
        #expect(during.contains { $0.hasPrefix("new-") && !$0.contains("-bin-") },
                "the float queries during the flip must see the uncommitted generation; got \(during)")

        for model in models {
            #expect(try await store.servingGeneration(for: model) == 0, "\(model) after rollback")
            let floatHits = try await store.findNearestFloat(probe: floatProbe, modelID: model, limit: 8)
            #expect(!floatHits.isEmpty)
            #expect(floatHits.allSatisfy { $0.itemID.hasPrefix("old-") && $0.generation == 0 },
                    "\(model) float lane serves the committed generation; got \(floatHits.map { ($0.itemID, $0.generation) })")
            let binaryHits = try await store.findNearest(probe: binaryProbe, modelID: model, limit: 8)
            #expect(!binaryHits.isEmpty)
            #expect(binaryHits.allSatisfy { $0.itemID.hasPrefix("old-") && $0.generation == 0 },
                    "\(model) binary lane serves the committed generation; got \(binaryHits.map { ($0.itemID, $0.generation) })")
        }
        await storage.close()
    }

    /// The binary index rebuilt from the table inside a flip follows the same
    /// rule. Inside the flip the hook runs `reclaimWholeRecordFloatRows` (the
    /// store holds binary rows only, so it deletes nothing), which rebuilds
    /// the binary index from the uncommitted generation, then queries each
    /// model. After the rollback the binary lane must serve generation 0
    /// again.
    ///
    /// Falsification: marking the rebuilt index built regardless of the flip
    /// serves `new-*` rows after the rollback.
    @Test("a binary index rebuilt during a flip that rolls back is not kept")
    func rolledBackFlipKeepsNoBinaryIndexRebuiltDuringIt() async throws {
        let storage = try await openFaultStorage("flip-rollback-binary")
        let models = [Self.modelID, Self.altModelID]
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0x17AB_0001_0002_0003)
        let builder = VectorStore(storage: storage)
        for prefix in ["old", "new"] {
            if prefix == "new" { _ = try await builder.beginShadowGeneration(modelIDs: models) }
            for model in models {
                for i in 0..<4 {
                    try await builder.addPayload(itemID: "\(prefix)-\(model)-\(i)", vectorIndex: 0,
                                                 payload: VectorPayload(engram: randomEngram(rng: &rng)),
                                                 modelID: model, modelVersion: "1", filedAt: now)
                }
            }
        }

        let probe = randomEngram(rng: &rng)
        let store = VectorStore(storage: storage)
        let duringFlip = MatchLog()
        storage.faultRowStore.onFault { [store] in
            let reclaimed = try await store.reclaimWholeRecordFloatRows()
            #expect(reclaimed.floatRows == 0 && reclaimed.graphRows == 0,
                    "a binary-only store has no float or graph rows to reclaim")
            for model in models {
                await duringFlip.append(try await store.findNearest(probe: probe, modelID: model, limit: 8))
            }
        }
        storage.faultRowStore.arm()
        await #expect(throws: (any Error).self) {
            try await store.publishShadowGeneration(modelIDs: models)
        }
        let during = await duringFlip.matches.map(\.itemID)
        #expect(during.contains { $0.hasPrefix("new-") },
                "the rebuild during the flip must see the uncommitted generation; got \(during)")

        for model in models {
            let hits = try await store.findNearest(probe: probe, modelID: model, limit: 8)
            #expect(!hits.isEmpty)
            #expect(hits.allSatisfy { $0.itemID.hasPrefix("old-") && $0.generation == 0 },
                    "\(model) binary lane serves the committed generation; got \(hits.map { ($0.itemID, $0.generation) })")
        }
        await storage.close()
    }
}
