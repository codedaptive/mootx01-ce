import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

private extension FederationStateActor {
    func setExhaustedTestClock() {
        hlcGenerator = HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max)
    }

    func testClockTime() -> HLC { hlcGenerator.currentTime() }
}

@Suite struct FederationStateActorHLCCounterExhaustionTests {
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

    private func change(_ rowID: UUID, hlc: HLC? = nil) -> TableChange {
        TableChange(table: "items", event: .insert, rowKey: rowID,
                    values: ["id": .uuid(rowID), "note": .text("local")], hlc: hlc)
    }

    // A sendable entry, and a fenced one that a fence purge would drop: both must survive.
    @Test(arguments: [false, true])
    func pushRefusalSendsNoEnvelopeAndRetainsEntry(fenced: Bool) async throws {
        let db = try await storage()
        let peerDB = try await storage()
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let peer = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest, storage: db)
        try await peer.enable(manifest: manifest, storage: peerDB)
        try await sender.pair(with: peer, family: HyperplaneFamilySpec(seed: 7))
        let rowID = UUID()
        let supplied = HLC(physicalTime: 100, logicalCount: 2, nodeID: 3)
        await sender.stateActor.recordOutbound(change(rowID, hlc: supplied))
        let before = try await FedOutboxStore.readBatch(from: db, table: "_fed_outbox")
        #expect(before.count == 1)
        #expect(before.first?.rowKey == rowID.uuidString)
        if fenced {
            let newlyFenced = try await db.transaction(isolation: .serializable) { txn in
                try await OutboundFenceStore.fenceEntries(
                    tableName: "items", rowKeys: [rowID], in: txn,
                    sideTable: FederationSyncEngine.outboundFenceTable)
            }
            #expect(newlyFenced == 1)
        }
        await sender.stateActor.setExhaustedTestClock()
        do {
            _ = try await sender.push()
            Issue.record("exhausted federation push must throw")
        } catch {
            #expect(error as? SyncError == .hlcCounterExhausted)
        }
        #expect(relay.drain(for: await peer.identity.publicKey).isEmpty)
        let after = try await FedOutboxStore.readBatch(from: db, table: "_fed_outbox")
        #expect(after.count == 1)
        #expect(after.first?.id == before.first?.id)
        #expect(after.first?.hlcWireBytes == before.first?.hlcWireBytes)
        try await sender.disable()
        try await peer.disable()
        await db.close()
        await peerDB.close()
    }

    @Test func observerRefusesMintButAcceptsSuppliedHLC() async throws {
        let db = try await storage()
        let sender = FederationSyncEngine()
        try await sender.enable(manifest: manifest, storage: db)
        let rowID = UUID()
        await sender.stateActor.setExhaustedTestClock()
        await sender.stateActor.recordOutbound(change(rowID))
        #expect(try await FedOutboxStore.readBatch(from: db, table: "_fed_outbox").isEmpty)
        #expect(try await db.rowStore.query(table: "_fed_sync_meta", where: nil).isEmpty)
        #expect(try await db.rowStore.query(table: "_fed_sync_meta_cols", where: nil).isEmpty)
        let time = await sender.stateActor.testClockTime()
        #expect(time.physicalTime == Int64.max)
        #expect(time.logicalCount == Int32.max)

        let supplied = HLC(physicalTime: 100, logicalCount: 2, nodeID: 3)
        await sender.stateActor.recordOutbound(change(rowID, hlc: supplied))
        let queued = try await FedOutboxStore.readBatch(from: db, table: "_fed_outbox")
        #expect(queued.count == 1)
        #expect(queued.first?.rowKey == rowID.uuidString)
        #expect(queued.first?.hlcWireBytes == Data(supplied.wireBytes))
        let payload = try #require(queued.first?.payload)
        let record = try JSONDecoder().decode(SyncRecord.self, from: payload)
        #expect(record.hlc.asHLC == supplied)
        try await sender.disable()
        await db.close()
    }
}
