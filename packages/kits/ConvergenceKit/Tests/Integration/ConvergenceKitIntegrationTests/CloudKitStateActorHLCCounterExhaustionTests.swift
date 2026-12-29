import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

private extension CloudKitStateActor {
    func setExhaustedTestClock() {
        hlcGenerator = HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max)
    }

    func testClockTime() -> HLC { hlcGenerator.currentTime() }
}

@Suite struct CloudKitStateActorHLCCounterExhaustionTests {
    private let manifest = SyncManifest(
        kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "HLC-EXHAUSTION",
        tables: [SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW)])

    private func storage() async throws -> any Storage {
        let result = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await result.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        return result
    }

    private func engine(_ storage: any Storage, cloud: CloudZoneFake) async throws -> CloudKitSyncEngine {
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.stateActor.enable(manifest: manifest, storage: storage)
        await engine.stateActor.detachDrainDebouncer()
        return engine
    }

    @Test func heartbeatRefusalPreservesPendingEntry() async throws {
        let db = try await storage()
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud)
        #expect(await sender.stateActor.currentIdentity != nil)
        let rowID = UUID()
        let entry = OutboxEntry(
            id: UUID(), tableName: "items", rowKey: rowID.uuidString, event: .insert,
            valuesData: try JSONEncoder().encode(SyncValueMap(["id": .uuid(rowID), "note": .text("pending")])),
            hlcWireBytes: Data(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1).wireBytes),
            enqueuedAt: "2026-01-01T00:00:00Z")
        try await OutboxStore.append(entry: entry, to: db)
        #expect(try await OutboxStore.readBatch(from: db).count == 1)
        await sender.stateActor.setExhaustedTestClock()
        do {
            _ = try await sender.push()
            Issue.record("exhausted heartbeat must throw")
        } catch {
            #expect(error as? SyncError == .hlcCounterExhausted)
        }
        #expect(await cloud.dataModifyCallCount == 0)
        #expect(await cloud.allDataRecords().isEmpty)
        let remaining = try await OutboxStore.readBatch(from: db)
        #expect(remaining.count == 1)
        #expect(remaining.first?.id == entry.id)
        #expect(remaining.first?.hlcWireBytes == entry.hlcWireBytes)
        try await sender.disable()
        await db.close()
    }

    @Test func observerRefusesMintButAcceptsSuppliedHLC() async throws {
        let db = try await storage()
        let sender = try await engine(db, cloud: CloudZoneFake())
        let rowID = UUID()
        await sender.stateActor.setExhaustedTestClock()
        await sender.stateActor.recordOutbound(TableChange(
            table: "items", event: .insert, rowKey: rowID,
            values: ["id": .uuid(rowID), "note": .text("local")]))
        #expect(try await OutboxStore.readBatch(from: db).isEmpty)
        #expect(try await db.rowStore.query(table: "_ck_sync_meta", where: nil).isEmpty)
        #expect(try await db.rowStore.query(table: "_ck_sync_meta_cols", where: nil).isEmpty)
        let time = await sender.stateActor.testClockTime()
        #expect(time.physicalTime == Int64.max)
        #expect(time.logicalCount == Int32.max)

        let supplied = HLC(physicalTime: 100, logicalCount: 2, nodeID: 3)
        await sender.stateActor.recordOutbound(TableChange(
            table: "items", event: .insert, rowKey: rowID,
            values: ["id": .uuid(rowID), "note": .text("local")], hlc: supplied))
        let queued = try await OutboxStore.readBatch(from: db)
        #expect(queued.count == 1)
        #expect(queued.first?.rowKey == rowID.uuidString)
        #expect(queued.first?.hlcWireBytes == Data(supplied.wireBytes))
        try await sender.disable()
        await db.close()
    }
}
