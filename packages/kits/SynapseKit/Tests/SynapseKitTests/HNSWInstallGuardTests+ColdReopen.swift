// HNSWInstallGuardTests+ColdReopen.swift
//
// A cold reopen moves HNSW membership when a session serving write is observed. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    @Test func coldReopenSessionServingWriteMovesMembershipAtObservation() async throws {
        let url = scratchURL("cold-cache-generation", "sqlite3")
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), residencyHint: .ramResident)
        let seedStorage = try SQLiteStorage(configuration: configuration)
        try await seedStorage.open(schema: VectorStore.schemaDeclaration)
        let seed = VectorStore(storage: seedStorage, hnswThreshold: Self.exactThreshold)
        let model = Self.modelID
        let old = Self.laneProbe
        let fresh: [Float] = [0, 1, 0, 0, 0, 0, 0, 0]
        let shadow = try await seed.beginShadowGeneration(modelIDs: [model])
        try #require(shadow[model] == 1)
        try await seed.addPayloads([VectorPayloadInput(
            itemID: "seed", vectorIndex: 0, payload: VectorPayload(floats: old),
            modelID: model, modelVersion: "1", filedAt: Self.filedAt)])
        try await seed.publishShadowGeneration(modelIDs: [model])
        await seedStorage.close()

        let database = try SQLiteStorage(configuration: configuration)
        let storage = ColdCacheHoldStorage(backing: database)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: Self.exactThreshold)
        let installs = AsyncStream<TableChange>.makeStream()
        let observed = AsyncStream<TableChange>.makeStream()
        let writeInstalls = NotificationCounter()
        await store._setResidentNotificationInstallProbe { changes in
            for change in changes {
                if change.values?["item_id"] == .text("new") { writeInstalls.increment() }
                installs.continuation.yield(change)
            }
        }
        await store._setCommittedChangeTapForTesting { observed.continuation.yield($0) }

        // A staged commit causes the non-sidecar recovery to install the registry snapshot.
        try await storage.transaction(isolation: .serializable) { txn in
            try await store.addPayloads([VectorPayloadInput(
                itemID: "setup", vectorIndex: 0, payload: VectorPayload(floats: old),
                modelID: model, modelVersion: "1", filedAt: Self.filedAt)], into: txn.rowStore)
        }
        for await change in installs.stream {
            if change.values?["item_id"] == .text("setup") { break }
        }
        _ = try await store.findNearestFloat(probe: old, modelID: model, limit: 10)
        try #require(await store.floatIndexResident(for: model))
        let initialWork = await store._residentNotificationWorkForTesting()
        try #require(initialWork.queued == 0 && !initialWork.scheduled)
        let before = await store._hnswMembershipStamp(for: model)

        // Hold the transaction return after SQLite commits, so observation precedes
        // the session's own revision fence and publication obligation.
        storage.arm()
        let write = Task {
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([VectorPayloadInput(
                    itemID: "new", vectorIndex: 0, payload: VectorPayload(floats: fresh),
                    modelID: model, modelVersion: "1", filedAt: Self.filedAt)], into: rows)
            }
        }
        for await change in observed.stream {
            if change.values?["item_id"] == .text("new") { break }
        }
        let work = await store._residentNotificationWorkForTesting()
        let after = await store._hnswMembershipStamp(for: model)
        let resident = await store.floatIndexResident(for: model)
        #expect(writeInstalls.value == 1, "the write must be acknowledged during observation")
        #expect(work.queued == 0 && !work.scheduled, "the write must take the installed-snapshot shortcut")
        #expect(after != before || !resident, "observation must invalidate the serving float lane")
        storage.release()
        try await write.value

        let hits = try await store.findNearestFloat(probe: fresh, modelID: model, limit: 10)
        #expect(hits.first?.itemID == "new")
        #expect(hits.contains { $0.itemID == "new" && $0.generation == 1 })
        #expect(try await store.servingGeneration(for: model) == 1)
        await storage.close()
    }
}
