// HNSWInstallGuardTests+FloatLaneScope.swift
//
// A float lane is never served under a generation it was not built from, and a
// scoped publish drops only the lanes of its models. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    /// A foreign publish cannot make an old exact lane answer under a new generation tag.
    @Test func floatLaneIsNeverServedUnderAGenerationItWasNotBuiltFrom() async throws {
        let url = scratchURL("generation-lanes-shared", "sqlite3")
        let first = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), residencyHint: .ramResident))
        let second = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), residencyHint: .ramResident))
        try await first.open(schema: VectorStore.schemaDeclaration)
        try await second.open(schema: VectorStore.schemaDeclaration)
        let reader = VectorStore(storage: first, hnswThreshold: Self.exactThreshold)
        let writer = VectorStore(storage: second, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneA], in: reader)

        try await stageLanes([Self.laneA], in: writer)
        try await writer.publishShadowGeneration(modelIDs: [Self.laneA])
        let keywords = try await reader.findByKeyword("new-", limit: 10)
        #expect(!keywords.isEmpty, "setup: keyword refresh must find the new generation")
        let nearest = try await reader.findNearestFloat(probe: Self.laneProbe, modelID: Self.laneA, limit: 10)
        let farthest = try await reader.findFarthestFloat(probe: Self.laneProbe, modelID: Self.laneA, limit: 10)
        #expect(!nearest.isEmpty, "nearest must return the new rows")
        #expect(nearest.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 },
                "nearest must return only new generation rows tagged 1")
        #expect(!farthest.isEmpty, "farthest must return the new rows")
        #expect(farthest.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 },
                "farthest must return only new generation rows tagged 1")
        await second.close()
        await first.close()
    }

    /// Farthest must reject a stale lane without a preceding nearest query rebuilding it.
    @Test func farthestFirstIsNeverServedFromAStaleLane() async throws {
        let url = scratchURL("generation-lanes-farthest-shared", "sqlite3")
        let first = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), residencyHint: .ramResident))
        let second = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0), residencyHint: .ramResident))
        try await first.open(schema: VectorStore.schemaDeclaration)
        try await second.open(schema: VectorStore.schemaDeclaration)
        let reader = VectorStore(storage: first, hnswThreshold: Self.exactThreshold)
        let writer = VectorStore(storage: second, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneA], in: reader)

        try await stageLanes([Self.laneA], in: writer)
        try await writer.publishShadowGeneration(modelIDs: [Self.laneA])
        let keywords = try await reader.findByKeyword("new-", limit: 10)
        #expect(!keywords.isEmpty, "setup: keyword refresh must find the new generation")
        #expect(await reader.floatIndexResident(for: Self.laneA),
                "setup: the stale lane must still be resident before farthest")
        let farthest = try await reader.findFarthestFloat(probe: Self.laneProbe, modelID: Self.laneA, limit: 10)
        #expect(!farthest.isEmpty, "farthest must return the new rows")
        #expect(farthest.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 },
                "farthest must return only new generation rows tagged 1")
        await second.close()
        await first.close()
    }

    /// Recovery handles a two-model scoped publish without invalidating an unrelated lane.
    @Test func twoScopedPublishesDropBothModelsAndKeepAThird() async throws {
        let storage = try await openStorage()
        let store = VectorStore(storage: storage, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneA, Self.laneC, Self.laneB], in: store)
        try await stageLanes([Self.laneA, Self.laneC], in: store)
        try await store.publishResidentIndex()
        #expect(await store.floatIndexResident(for: Self.laneB), "setup: B remains resident after draining")

        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Self.laneA, Self.laneC], into: rows)
        }
        let counter = NotificationCounter()
        await store._setCommittedChangeTapForTesting { _ in counter.increment() }
        // A worker needs a non-empty queue; waiting could let it recover first.
        let work = await store._residentNotificationWorkForTesting()
        try #require(work.queued == 0 && !work.scheduled, "queue empty after the participant commit")
        try #require(!(await store.floatIndexResident(for: Self.laneA)))
        try #require(!(await store.floatIndexResident(for: Self.laneC)))
        let a = await store._hnswMembershipStamp(for: Self.laneA)
        let c = await store._hnswMembershipStamp(for: Self.laneC)
        let b = await store._hnswMembershipStamp(for: Self.laneB)
        try await store.publishResidentIndex()
        await store._setCommittedChangeTapForTesting(nil)
        try #require(counter.value == 0,
                     "no notification was delivered between the queue check and the end of the explicit recovery")

        #expect(await store._hnswMembershipStamp(for: Self.laneA).model > a.model,
                "recovery must move A's per-model stamp")
        #expect(await store._hnswMembershipStamp(for: Self.laneC).model > c.model,
                "recovery must move C's per-model stamp")
        #expect(!(await store.floatIndexResident(for: Self.laneA)), "A's lane must be dropped")
        #expect(!(await store.floatIndexResident(for: Self.laneC)), "C's lane must be dropped")
        #expect(await store.floatIndexResident(for: Self.laneB), "B's lane must remain resident")
        #expect(await store._hnswMembershipStamp(for: Self.laneB) == b, "B's stamp must not move")
        await storage.close()
    }

    /// A failed recovery introduces unknown debt that drops all lanes on retry.
    @Test func unknownScopeDebtStillDropsEveryLane() async throws {
        let storage = try await openStorage()
        let sidecar = scratchURL("generation-lane-recovery", "vec")
        let store = VectorStore(storage: storage, sidecarURL: sidecar, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneB], in: store)
        try await stageLanes([Self.laneA], in: store)
        try await store.publishResidentIndex()
        let before = await store._hnswMembershipStamp(for: Self.laneB)
        #expect(await store.floatIndexResident(for: Self.laneB), "setup: B is resident")
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Self.laneA], into: rows)
        }

        if FileManager.default.fileExists(atPath: sidecar.path) {
            try FileManager.default.removeItem(at: sidecar)
        }
        try FileManager.default.createDirectory(at: sidecar, withIntermediateDirectories: false)
        var failed = false
        do {
            try await store.publishResidentIndex()
        } catch {
            failed = true
        }
        try FileManager.default.removeItem(at: sidecar)
        try #require(failed, "the blocked sidecar must make owed recovery throw")
        try await store.publishResidentIndex()
        #expect(!(await store.floatIndexResident(for: Self.laneB)), "unknown debt must drop B's lane")
        #expect(await store._hnswMembershipStamp(for: Self.laneB).all > before.all,
                "unknown debt must move the store-wide stamp")
        await storage.close()
    }
}
