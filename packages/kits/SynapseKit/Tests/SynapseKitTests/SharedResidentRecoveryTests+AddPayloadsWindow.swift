// SharedResidentRecoveryTests+AddPayloadsWindow.swift

import Foundation
import Testing
import PersistenceKit
@testable import SynapseKit

extension SharedResidentRecoveryTests {
    @Test(arguments: [WriteMirrorSite.committed, .floatApply])
    func foreignCommitInAddPayloadsWindowServesCommittedRow(seam: WriteMirrorSite) async throws {
        let rig = try await Rig.make(sidecar: false)
        let store = rig.store
        let storage = rig.storage
        let item = "window-position"
        let initial = FloatRow(item: item, vector: [0, 0, 1, 0])
        let batch = FloatRow(item: item, vector: [1, 0, 0, 0])
        let foreignPayload = VectorPayload(floats: [0, 1, 0, 0])
        let seeds = (0..<9).map {
            FloatRow(item: "seed-\($0)", vector: [0, 0, 1, Float($0 + 1) / 10])
        }
        try await storage.transaction(isolation: .serializable) { (txn: any StorageTransaction) async throws -> Void in
            try await store.addPayloads(floatInputs(seeds + [initial]), into: txn.rowStore)
        }
        let seeded = try #require(try await rig.committedRows()[item])
        await rig.installed.wait(for: try #require(committedKey(of: seeded)))
        try await store.publishResidentIndex()
        _ = try await store.findNearestFloat(probe: [0, 0, 1, 0], modelID: floatModelID, limit: 1)
        try await store.rebuildHNSWIndex(for: floatModelID)
        let lane = await floatLane(store)
        try #require(lane.floatResident && lane.graphResident)
        #expect(lane.liveCount == 10)
        #expect(await store.hnswResidentNodeCounts(for: floatModelID)?.live == 10)
        let settled = await store._residentNotificationWorkForTesting()
        try #require(settled.queued == 0 && !settled.scheduled)
        try #require(storage.scripted.subscriberCount > 0)

        let foreignID = UUID()
        var foreignValues = seeded
        foreignValues["id"] = .uuid(foreignID)
        foreignValues["payload"] = .blob(Data(foreignPayload.bytes))
        let foreign = foreignValues
        let received = RecoveryLatch()
        let fired = RecoveryLatch()
        await store._setCommittedChangeTapForTesting { change in
            if change.values?["id"] == .uuid(foreignID) { received.raise() }
        }

        storage.scripted.hold()
        await store._armWriteMirrorInterleave(at: seam) { current in
            _ = try await storage.rowStore.upsert(table: "vectors", values: foreign, conflictColumns: uniqueColumns)
            storage.scripted.release()
            await received.wait()
            _ = await current._residentNotificationWorkForTesting()
            fired.raise()
        }
        try await store.addPayloads(floatInputs([batch]))
        storage.scripted.release()
        try #require(fired.isRaised, "the selected seam must fire and handle the foreign commit")

        #expect(await store.floatIndexLiveSlotCount(itemID: item, vectorIndex: 0, modelID: floatModelID) == 1)
        #expect(await store.hnswResidentNodeCounts(for: floatModelID)?.live == 10)
        #expect(await floatLane(store).liveCount == 10)
        for metric in [FloatMetric.cosine, .l2] {
            let foreignHits = try await store.findNearestFloat(probe: [0, 1, 0, 0], modelID: floatModelID, limit: 10, metric: metric)
            #expect(foreignHits.first?.itemID == item && foreignHits.first?.distance == 0)
            #expect(foreignHits.filter { $0.itemID == item }.count == 1)
            let batchHits = try await store.findNearestFloat(probe: [1, 0, 0, 0], modelID: floatModelID, limit: 10, metric: metric)
            #expect(!batchHits.contains { $0.itemID == item && $0.distance == 0 })
        }
        let committed = try #require(try await rig.committedRows()[item])
        #expect(committed["payload"] == .blob(Data(VectorPayload(floats: [0, 1, 0, 0]).bytes)))
        #expect(committed["vector_index"] == .int(0))
        #expect(committed["model_id"] == .text(floatModelID))
    }
}
