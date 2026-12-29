// ShadowSwapTests+FlipAndReclaimOverlap.swift: a load during an open flip, and a begin during reclaim.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    /// A query-path HNSW load that reaches its install while a publish flip is
    /// open installs no graph, and the query is answered by the exact index. A
    /// load reads the serving generation while the flip's transaction is open,
    /// so a flip open at its install may have changed the rows it matched; the
    /// install is refused and the next query loads again.
    ///
    /// A cosine query above the HNSW threshold reaches the load during a flip
    /// only for a model whose float index is already cached, because the float
    /// index is not built while a flip is open. So the model's float index is
    /// cached before the flip by an L2 query, which the exact index answers and
    /// which loads no graph. The model's serving-generation cache is warm from
    /// that build, so the load inside the flip matches the persisted generation
    /// 0 topology and the flip guard is the only thing between it and the
    /// install. Inside the flip the hook runs a cosine query: no graph may be
    /// resident afterwards, and the hits must be the exact top hits of the
    /// committed generation. After the rollback the next query loads that
    /// persisted topology, so the refusal was for the open flip and not for the
    /// rows.
    ///
    /// Falsification: a load that does not check that no flip is open at its
    /// install installs the generation 0 graph inside the flip. Its twin for a
    /// flip that opened and closed during the load is
    /// `loadRefusesInstallAfterPublishFlipMovedEpoch`, in
    /// HNSWInstallGuardTests.swift.
    @Test("a query-path load that reaches its install while a publish flip is open installs no graph")
    func loadRefusesInstallWhilePublishFlipOpen() async throws {
        let storage = try await openFaultStorage("load-refuses-install-flip-open")
        let models = [Self.modelID, Self.altModelID]
        let tested = Self.modelID
        let threshold: UInt32 = 4
        // Above the HNSW threshold, so a cosine query takes the graph path.
        let count = Int(threshold) + 1
        var rng = makeRNG(seed: 0x16AB_0001_0002_0004)
        let builder = VectorStore(storage: storage, hnswThreshold: threshold)
        // The serving rows of the tested model, for the independent ranking.
        var servingRows: [(id: String, v: [Float])] = []
        for model in models {
            let rows = try await populateServing(
                store: builder, modelID: model, count: count, rng: &rng, prefix: "old-\(model)")
            if model == tested { servingRows = rows }
        }
        // Persist the serving generation's topology, which the load reads.
        try await builder.rebuildHNSWIndex(for: tested)
        _ = try await builder.beginShadowGeneration(modelIDs: models)
        for model in models {
            try await populateServing(store: builder, modelID: model, count: count, rng: &rng, prefix: "new-\(model)")
        }

        let probe = servingRows[0].v
        let store = VectorStore(storage: storage, hnswThreshold: threshold)
        #expect(try await store.hnswGraphRowCount(for: tested) > 0, "setup: the topology must be persisted")
        // Cache the float index while no flip is open.
        _ = try await store.findNearestFloat(probe: probe, modelID: tested, limit: 4, metric: .l2)
        #expect(await store.floatIndexResident(for: tested), "setup: the L2 query must cache the float index")
        #expect(await !store.hnswIndexResident(for: tested), "setup: an L2 query loads no graph")

        let duringFlip = FlipQueryLog()
        storage.faultRowStore.onFault { [store] in
            let hits = try await store.findNearestFloat(probe: probe, modelID: tested, limit: 4)
            await duringFlip.record(
                floatResident: await store.floatIndexResident(for: tested),
                graphResident: await store.hnswIndexResident(for: tested),
                hits: hits)
        }
        storage.faultRowStore.arm()
        await #expect(throws: (any Error).self) {
            try await store.publishShadowGeneration(modelIDs: models)
        }

        #expect(await duringFlip.ran, "the hook ran inside the flip")
        #expect(await duringFlip.floatResident,
                "the cached float index must survive into the flip, or the query never reaches the load")
        #expect(await !duringFlip.graphResident,
                "a load that reached its install inside the flip must not install its graph")
        let hits = await duringFlip.hits
        #expect(hits.map(\.itemID) == exactCosineTop(servingRows, probe, 4),
                "the exact index must answer inside the flip with the exact top hits; got \(hits.map { ($0.itemID, $0.generation) })")
        #expect(hits.allSatisfy { $0.generation == 0 },
                "inside the flip only generation 0 answers; got \(hits.map { ($0.itemID, $0.generation) })")

        // After the rollback no flip overlaps, so the next query loads the persisted topology.
        let after = try await store.findNearestFloat(probe: probe, modelID: tested, limit: 4)
        #expect(await store.hnswIndexResident(for: tested),
                "after the rollback the load must install the persisted graph")
        #expect(await store.lastServedGraphGeneration(for: tested) == 0,
                "the graph that answers must carry the serving generation")
        #expect((await store.hnswBuildCount)[tested] ?? 0 == 0, "the graph must come from a load, never a rebuild")
        #expect(after.first?.itemID == servingRows[0].id,
                "the probe's own row must be the top hit; got \(after.map { ($0.itemID, $0.generation) })")
        await storage.close()
    }

    /// Reclaim lists the registry, then works through the models. A begin
    /// that lands after the listing must keep its shadow: the rows written
    /// into it survive, and the registry still records it as building.
    @Test("a begin that lands during reclaim keeps its shadow rows and its building state")
    func reclaimKeepsShadowBegunDuringIt() async throws {
        let storage = try await openFaultStorage("reclaim-begin-race")
        let store = VectorStore(storage: storage)
        var rng = makeRNG(seed: 0x18AB_0001_0002_0003)
        let now = Date(timeIntervalSince1970: 1_700_000_002)
        try await populateServing(store: store, modelID: Self.modelID, count: 4, rng: &rng, prefix: "gen0")
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        try await populateServing(store: store, modelID: Self.modelID, count: 4, rng: &rng, prefix: "gen1")
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        let late = randomVector(dim: Self.dim, rng: &rng)
        storage.faultRowStore.afterRegistryScan { [store] in
            _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
            try await store.addPayload(itemID: "late", vectorIndex: 0, payload: VectorPayload(floats: late),
                                       modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        _ = try await store.reclaimSupersededGenerations()

        #expect(try await store.buildingShadowGenerations() == [Self.modelID: 2])
        func rows(at generation: Int64) async throws -> Int {
            try await storage.rowStore.count(table: "vectors", where: .and([
                .eq(Column(table: "vectors", name: "model_id"), .text(Self.modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(generation))]))
        }
        #expect(try await rows(at: 2) == 1, "the row written into the new shadow survives reclaim")
        #expect(try await rows(at: 1) == 4, "serving rows survive")
        #expect(try await rows(at: 0) == 0, "superseded rows are reclaimed")
        await storage.close()
    }
}
