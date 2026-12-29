// ShadowSwapTests+FlipIndexes.swift: binary results and HNSW graphs made inside a flip.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    /// A binary result made inside an open flip tags each hit with the
    /// generation of the row it was built from, even when the store cached
    /// `servingGeneration` before the flip began. The store reads generation 0
    /// for both models first (caching 0, binary index still unbuilt); inside
    /// the flip the hook queries each model. Every `new-*` hit must carry
    /// generation 1 and every `old-*` hit generation 0. After the rollback the
    /// binary lane serves generation 0 again.
    ///
    /// Falsification: tagging in-flip hits from the cached generation reports
    /// `new-*` rows at generation 0.
    @Test("a binary result made inside a flip carries the generation of its rows")
    func inFlipBinaryResultCarriesTheGenerationOfItsRows() async throws {
        let storage = try await openFaultStorage("flip-binary-generation-tag")
        let models = [Self.modelID, Self.altModelID]
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0x18AB_0001_0002_0003)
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
        for model in models {
            #expect(try await store.servingGeneration(for: model) == 0, "\(model) serves 0 before the flip")
        }
        let duringFlip = MatchLog()
        storage.faultRowStore.onFault { [store] in
            for model in models {
                await duringFlip.append(try await store.findNearest(probe: probe, modelID: model, limit: 8))
            }
        }
        storage.faultRowStore.arm()
        await #expect(throws: (any Error).self) {
            try await store.publishShadowGeneration(modelIDs: models)
        }
        let during = await duringFlip.matches
        #expect(during.contains { $0.itemID.hasPrefix("new-") },
                "the binary queries during the flip must see the uncommitted generation; got \(during.map(\.itemID))")
        #expect(during.allSatisfy { $0.generation == ($0.itemID.hasPrefix("new-") ? 1 : 0) },
                "each in-flip hit carries the generation of its row; got \(during.map { ($0.itemID, $0.generation) })")

        for model in models {
            let hits = try await store.findNearest(probe: probe, modelID: model, limit: 8)
            #expect(!hits.isEmpty)
            #expect(hits.allSatisfy { $0.itemID.hasPrefix("old-") && $0.generation == 0 },
                    "\(model) binary lane serves the committed generation; got \(hits.map { ($0.itemID, $0.generation) })")
        }
        await storage.close()
    }

    /// The HNSW graph follows the same rule as the registry caches: a graph
    /// built while a flip is open is not kept. The fault fails the flip's
    /// second registry write, so exactly one model has flipped when the hook
    /// runs; the hook finds it and rebuilds its graph, reading the uncommitted
    /// generation (the store has made no committed read to cache). After the
    /// rollback no model may hold a resident graph, and every model serves
    /// generation 0.
    ///
    /// Falsification: installing the graph the rebuild inside the flip
    /// produced leaves it resident after the rollback.
    @Test("an HNSW graph rebuilt during a flip that rolls back is not kept")
    func rolledBackFlipKeepsNoHNSWGraphRebuiltDuringIt() async throws {
        let storage = try await openFaultStorage("flip-rollback-hnsw")
        let models = [Self.modelID, Self.altModelID]
        let threshold: UInt32 = 4
        // Above the HNSW threshold, so a rebuild builds a graph and a cosine
        // query takes the graph path.
        let count = Int(threshold) + 1
        var rng = makeRNG(seed: 0x16AB_0001_0002_0003)
        let builder = VectorStore(storage: storage, hnswThreshold: threshold)
        for model in models {
            try await populateServing(store: builder, modelID: model, count: count, rng: &rng, prefix: "old-\(model)")
        }
        _ = try await builder.beginShadowGeneration(modelIDs: models)
        for model in models {
            try await populateServing(store: builder, modelID: model, count: count, rng: &rng, prefix: "new-\(model)")
        }

        let store = VectorStore(storage: storage, hnswThreshold: threshold)
        let rebuilt = GenerationLog()
        storage.faultRowStore.onFault { [store] in
            for model in models {
                guard try await store.servingGeneration(for: model) == 1 else { continue }
                try await store.rebuildHNSWIndex(for: model)
                await rebuilt.append(1)
            }
        }
        storage.faultRowStore.arm()
        await #expect(throws: (any Error).self) {
            try await store.publishShadowGeneration(modelIDs: models)
        }
        #expect(await rebuilt.values == [1], "the hook rebuilt the flipped model's graph inside the flip")

        let probe = randomVector(dim: Self.dim, rng: &rng)
        for model in models {
            #expect(!(await store.hnswIndexResident(for: model)),
                    "\(model): a graph from the rolled-back generation is resident")
            #expect((await store.hnswBuildCount)[model] == nil, "\(model): no rebuild was kept")
            let hits = try await store.findNearestFloat(probe: probe, modelID: model, limit: 4)
            #expect(!hits.isEmpty)
            #expect(hits.allSatisfy { $0.itemID.hasPrefix("old-") && $0.generation == 0 },
                    "\(model) serves the committed generation; got \(hits.map { ($0.itemID, $0.generation) })")
        }
        await storage.close()
    }
}
