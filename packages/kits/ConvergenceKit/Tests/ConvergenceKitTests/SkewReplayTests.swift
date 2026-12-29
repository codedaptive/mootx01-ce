import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestApp",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("name")],
                primaryKey: ["id"]
            )
        ]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

// MARK: - SkewReplay unit tests

@Suite("SkewReplay — drain, delete, count")
struct SkewReplayTests {

    @Test("drainReady: returns only entries matching currentVersion")
    func drainReadyFiltersVersion() async throws {
        let storage = try await makeStorage()
        let r1 = makeSyncRecord(schemaVersion: 2)  // should be drained
        let r2 = makeSyncRecord(schemaVersion: 3)  // should remain
        let r3 = makeSyncRecord(schemaVersion: 2)  // should be drained
        try await PendingSkewQueue.enqueue(r1, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        try await PendingSkewQueue.enqueue(r2, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        try await PendingSkewQueue.enqueue(r3, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)

        let ready = try await SkewReplay.drainReady(
            currentVersion: 2,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(ready.count == 2)
        // Verify records round-trip correctly.
        let returnedVersions = ready.map { $0.record.schemaVersion }
        #expect(returnedVersions.allSatisfy { $0 == 2 })
    }

    @Test("drainReady: empty result when no entries match version")
    func drainReadyEmpty() async throws {
        let storage = try await makeStorage()
        let r1 = makeSyncRecord(schemaVersion: 3)
        try await PendingSkewQueue.enqueue(r1, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)

        let ready = try await SkewReplay.drainReady(
            currentVersion: 2,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(ready.isEmpty)
    }

    @Test("drainReady: does not delete entries — read-without-consume")
    func drainReadyDoesNotDelete() async throws {
        let storage = try await makeStorage()
        let r1 = makeSyncRecord(schemaVersion: 2)
        try await PendingSkewQueue.enqueue(r1, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)

        _ = try await SkewReplay.drainReady(
            currentVersion: 2,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        // Entry still present after drainReady.
        let count = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(count == 1)
    }

    @Test("deleteApplied: removes specified IDs, leaves others intact")
    func deleteApplied() async throws {
        let storage = try await makeStorage()
        let r1 = makeSyncRecord(schemaVersion: 2)
        let r2 = makeSyncRecord(schemaVersion: 2)
        try await PendingSkewQueue.enqueue(r1, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)
        try await PendingSkewQueue.enqueue(r2, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst)

        let ready = try await SkewReplay.drainReady(
            currentVersion: 2,
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(ready.count == 2)

        // Delete only the first entry.
        let firstID = ready[0].id
        try await SkewReplay.deleteApplied(
            ids: [firstID],
            from: storage,
            sideTable: CKSideSchema.pendingSkewTable
        )
        let after = try await storage.rowStore.count(
            table: CKSideSchema.pendingSkewTable, where: nil
        )
        #expect(after == 1)
    }

    @Test("countHeld: counts all entries regardless of schema_version")
    func countHeld() async throws {
        let storage = try await makeStorage()
        try await PendingSkewQueue.enqueue(
            makeSyncRecord(schemaVersion: 2), to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        try await PendingSkewQueue.enqueue(
            makeSyncRecord(schemaVersion: 3), to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        try await PendingSkewQueue.enqueue(
            makeSyncRecord(schemaVersion: 4), to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        let held = try await SkewReplay.countHeld(
            from: storage, sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(held == 3)
    }

    @Test("payload round-trips: SyncRecord survives encode→store→decode")
    func payloadRoundTrip() async throws {
        let storage = try await makeStorage()
        let rowKey = UUID()
        let original = SyncRecord(
            table: "items",
            event: .update,
            rowKey: rowKey,
            values: SyncValueMap(["name": .text("round-trip test")]),
            hlc: PackedHLC(HLC(physicalTime: 9000, logicalCount: 3, nodeID: 5)),
            schemaVersion: 2,
            kitID: "TestKit"
        )
        try await PendingSkewQueue.enqueue(
            original, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: skewNowFirst
        )
        let ready = try await SkewReplay.drainReady(
            currentVersion: 2, from: storage, sideTable: CKSideSchema.pendingSkewTable
        )
        #expect(ready.count == 1)
        let recovered = ready[0].record
        #expect(recovered.table == original.table)
        #expect(recovered.rowKey == original.rowKey)
        #expect(recovered.schemaVersion == original.schemaVersion)
        #expect(recovered.kitID == original.kitID)
        #expect(recovered.hlc.physicalTime == original.hlc.physicalTime)
        #expect(recovered.hlc.logicalCount == original.hlc.logicalCount)
        #expect(recovered.hlc.nodeID == original.hlc.nodeID)
    }
}
