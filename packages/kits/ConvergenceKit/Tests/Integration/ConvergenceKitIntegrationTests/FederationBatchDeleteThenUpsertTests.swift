// Federation reads the tombstone after each delete: LWW and field LWW reject < D,
// while append-only with tombstones rejects <= D; newer upserts revive the row.

import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite struct FederationBatchDeleteThenUpsertTests {
    @Test(arguments: [
        (ConflictPolicy.lastWriterWinsByHLC, Int64(1000), false),
        (.lastWriterWinsByHLC, 2000, true), (.lastWriterWinsByHLC, 3000, true),
        (.appendOnly, 1000, false), (.appendOnly, 2000, false), (.appendOnly, 3000, true),
        (.fieldLevelLWW, 1000, false), (.fieldLevelLWW, 2000, true), (.fieldLevelLWW, 3000, true),
    ])
    func deleteThenUpsert(testCase: (policy: ConflictPolicy, upsertTime: Int64, present: Bool)) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
        ]))
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        let rowID = UUID()
        _ = try await storage.rowStore.upsert(table: "items", values: ["id": .uuid(rowID), "note": .text("before")], conflictColumns: ["id"])
        let deleteHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let upsertHLC = HLC(physicalTime: testCase.upsertTime, logicalCount: 0, nodeID: 1)
        let delete = SyncRecord(table: "items", event: .delete, rowKey: rowID, values: nil,
            hlc: PackedHLC(deleteHLC), schemaVersion: 1, kitID: "TestKit")
        let upsert = SyncRecord(table: "items", event: .update, rowKey: rowID,
            values: SyncValueMap(["id": .uuid(rowID), "note": .text("revived")]),
            hlc: PackedHLC(upsertHLC), schemaVersion: 1, kitID: "TestKit",
            columnHLCs: ColumnHLCMap.stampAll(keys: ["note"], hlc: PackedHLC(upsertHLC)))
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: testCase.policy, allowsTombstones: true)
        let actor = FederationStateActor()
        try await actor.applyInbound(delete, syncedTable: table, storage: storage)
        try await actor.applyInbound(upsert, syncedTable: table, storage: storage)
        let row = try await storage.rowStore.query(table: "items", where: nil).first
        #expect((row != nil) == testCase.present)
        if testCase.present { #expect(row?["note"] == .text("revived")) }
        if testCase.upsertTime == 1000 {
            let meta = try #require(try await storage.rowStore.query(table: "_fed_sync_meta", where: nil).first)
            #expect(meta["is_deleted"] == .int(1))
            #expect(meta["sync_hlc_wire"] == .blob(Data(deleteHLC.wireBytes)))
        }
    }
}
