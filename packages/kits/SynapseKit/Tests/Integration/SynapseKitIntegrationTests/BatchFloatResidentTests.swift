import Foundation
import Testing
import PersistenceKit
@testable import SynapseKit

@Suite("Batch writes reach resident float lanes", .scratchDirectory)
struct BatchFloatResidentTests {
    @Test func batchFloatRowsReachResidentLanes() async throws {
        let (storage, store) = try await BatchFloatFixture.seed()
        let model = BatchFloatFixture.model
        let builds = await store.hnswBuildCount[model] ?? 0
        let persisted = try await store.hnswGraphRowCount(for: model)
        try await store.addPayloads([
            BatchFloatFixture.input("new-a", BatchFloatFixture.a),
            BatchFloatFixture.input("new-b", BatchFloatFixture.b),
        ])
        #expect(await store.hnswIndexResident(for: model))
        #expect(await store.floatIndexResident(for: model))
        #expect(await store.hnswResidentNodeCounts(for: model)?.live == 10)
        #expect(await store.liveFloatCount(for: model) == 10)
        #expect(await store.hnswBuildCount[model] ?? 0 == builds)
        try await store.flush()
        #expect(try await store.hnswGraphRowCount(for: model) >= persisted + 2)
        for (id, vector) in [("new-a", BatchFloatFixture.a), ("new-b", BatchFloatFixture.b)] {
            let hits = try await store.findNearestFloat(probe: vector, modelID: model, limit: 1)
            #expect(hits.first?.itemID == id && hits.first?.distance == 0)
        }
        await storage.close()
    }

    @Test func batchReplacedVectorSupersedesOldNode() async throws {
        let (storage, store) = try await BatchFloatFixture.seed()
        let model = BatchFloatFixture.model
        try await store.addPayloads([
            BatchFloatFixture.input("seed-0", BatchFloatFixture.a),
            BatchFloatFixture.input("seed-1", BatchFloatFixture.b),
            BatchFloatFixture.input("seed-1", BatchFloatFixture.c),
        ])
        #expect(await store.hnswIndexResident(for: model))
        #expect(await store.floatIndexResident(for: model))
        #expect(await store.hnswResidentNodeCounts(for: model)?.live == 8)
        #expect(await store.liveFloatCount(for: model) == 8)
        for metric in [FloatMetric.cosine, .l2] {
            let replaced = try await store.findNearestFloat(probe: BatchFloatFixture.a, modelID: model, limit: 8, metric: metric)
            #expect(replaced.first?.itemID == "seed-0" && replaced.first?.distance == 0)
            let last = try await store.findNearestFloat(probe: BatchFloatFixture.c, modelID: model, limit: 8, metric: metric)
            #expect(last.first?.itemID == "seed-1" && last.first?.distance == 0)
            let old = try await store.findNearestFloat(probe: [1, 1, 1, 0.25], modelID: model, limit: 8, metric: metric)
            #expect(!old.contains { $0.itemID == "seed-0" && $0.distance == 0 })
            let overwritten = try await store.findNearestFloat(probe: BatchFloatFixture.b, modelID: model, limit: 8, metric: metric)
            #expect(!overwritten.contains { $0.itemID == "seed-1" && $0.distance == 0 })
        }
        await storage.close()
    }

    @Test(arguments: [false, true])
    func batchChangeOfKindDropsFloatLane(lastIsFloat: Bool) async throws {
        let (storage, store) = try await BatchFloatFixture.seed()
        let model = BatchFloatFixture.model
        let binary = VectorPayloadInput(itemID: "seed-0", vectorIndex: 0,
            payload: VectorPayload(engram: engramFor(123)), modelID: model,
            modelVersion: "1", filedAt: BatchFloatFixture.now)
        let float = BatchFloatFixture.input("seed-0", BatchFloatFixture.a)
        try await store.addPayloads(lastIsFloat ? [binary, float] : [float, binary])
        #expect(await store.hnswIndexResident(for: model) == lastIsFloat)
        #expect(await store.floatIndexResident(for: model) == lastIsFloat)
        if lastIsFloat {
            let hits = try await store.findNearestFloat(probe: BatchFloatFixture.a, modelID: model, limit: 1)
            #expect(hits.first?.itemID == "seed-0" && hits.first?.distance == 0)
        }
        await storage.close()
    }

    @Test func callerStoreBatchReachesLaneOnlyAfterCommit() async throws {
        let (storage, store) = try await BatchFloatFixture.seed()
        let model = BatchFloatFixture.model
        let (changes, continuation) = AsyncStream<TableChange>.makeStream()
        await store._setResidentNotificationInstallProbe { changes in
            for change in changes { continuation.yield(change) }
        }
        try await storage.transaction { txn in
            try await store.addPayloads([BatchFloatFixture.input("committed", BatchFloatFixture.a)], into: txn.rowStore)
            #expect(await store.hnswIndexResident(for: model))
            #expect(await store.floatIndexResident(for: model))
            #expect(await store.hnswResidentNodeCounts(for: model)?.live == 8)
            #expect(await store.liveFloatCount(for: model) == 8)
        }
        for await change in changes where change.itemID == "committed" { break }
        #expect(await store.hnswIndexResident(for: model))
        #expect(await store.floatIndexResident(for: model))
        // The probe reports a float row at receipt; the commit worker or the
        // next float query applies it, so the counts are read after the query.
        let hits = try await store.findNearestFloat(probe: BatchFloatFixture.a, modelID: model, limit: 1)
        #expect(hits.first?.itemID == "committed" && hits.first?.distance == 0)
        #expect(await store.hnswResidentNodeCounts(for: model)?.live == 9)
        #expect(await store.liveFloatCount(for: model) == 9)
        do {
            try await storage.transaction { txn in
                try await store.addPayloads([BatchFloatFixture.input("rolled-back", BatchFloatFixture.b)], into: txn.rowStore)
                #expect(await store.hnswResidentNodeCounts(for: model)?.live == 9)
                throw RecoveryRollback()
            }
        } catch is RecoveryRollback {}
        #expect(await store.hnswIndexResident(for: model))
        #expect(await store.floatIndexResident(for: model))
        #expect(await store.hnswResidentNodeCounts(for: model)?.live == 9)
        #expect(await store.liveFloatCount(for: model) == 9)
        #expect(try await store.getPayload(itemID: "rolled-back", vectorIndex: 0, modelID: model) == nil)
        await storage.close()
    }
}
