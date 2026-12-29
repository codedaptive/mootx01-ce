import Foundation
import Testing
import CloudKit
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
@testable import ConvergenceKitCloudKitTestSupport

@Suite struct CloudKitUpdateBodyAdoptionTests {
    private func record(columnHLCs: ColumnHLCMap? = nil) throws -> CKRecord {
        try CKRecordMapping.record(
            from: ["title": .text("value")], table: "items", rowKey: UUID(),
            hlc: HLC(physicalTime: 10, logicalCount: 0, nodeID: 1),
            schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName),
            columnHLCs: columnHLCs)
    }

    private func storage() async throws -> any Storage {
        let result = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await result.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("title"), .text("body")], primaryKey: ["id"])
        ]))
        try await CKSideSchema.ensure(storage: result)
        return result
    }

    private func clock(_ value: Int64) -> PackedHLC {
        PackedHLC(HLC(physicalTime: value, logicalCount: 0, nodeID: 1))
    }

    @Test func concurrent_peer_edit_survives_full_body_update() async throws {
        let target = try await storage()
        let id = UUID()
        _ = try await target.rowStore.insert(table: "items", values: ["id": .uuid(id), "title": .text("peer"), "body": .text("old")])
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(200), "body": clock(100)]),
                                          to: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: id)
        let encoded = try CKRecordMapping.record(
            from: ["id": .uuid(id), "title": .text("stale"), "body": .text("new")],
            table: "items", rowKey: id, hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName),
            columnHLCs: ColumnHLCMap(entries: ["body": clock(300)]))
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        try await engine.stateActor.applyInbound(CKRecordMapping.decode(encoded),
            syncedTable: SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW), storage: target)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(rows.first?["title"] == .text("peer"))
        #expect(rows.first?["body"] == .text("new"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: id)
        #expect(stamps.entries["title"] == clock(200))
    }

    @Test func absent_row_created_whole_with_only_changed_column_stamped() async throws {
        let target = try await storage()
        let id = UUID()
        let map = ColumnHLCMap(entries: ["body": clock(300)])
        let encoded = try CKRecordMapping.record(
            from: ["id": .uuid(id), "title": .text("whole"), "body": .text("new")],
            table: "items", rowKey: id, hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName), columnHLCs: map)
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        try await engine.stateActor.applyInbound(CKRecordMapping.decode(encoded),
            syncedTable: SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW), storage: target)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(rows.first?["title"] == .text("whole"))
        #expect(rows.first?["body"] == .text("new"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: id)
        #expect(stamps == map)
    }

    private func manifest(_ policy: ConflictPolicy, excluded: Set<String> = [], encrypted: Bool = false) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy, excludedColumns: excluded)
        ], encryptedContentColumns: encrypted ? ["items": ["sealed"]] : [:])
    }

    private func engine(_ db: any Storage, cloud: CloudZoneFake, manifest: SyncManifest) async throws -> CloudKitSyncEngine {
        let result = CloudKitSyncEngine(containerIdentifier: nil)
        await result.stateActor.setTestDatabase(cloud)
        try await result.enable(manifest: manifest, storage: db)
        await result.stateActor.detachDrainDebouncer()
        return result
    }

    private func heldText(_ policy: ConflictPolicy) async throws {
        let db = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await db.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("title")], primaryKey: ["id"])
        ]))
        _ = try await db.rowStore.insert(table: "items", values: ["id": .text("alpha"), "title": .text("mine")])
        let cloud = CloudZoneFake()
        let receiver = try await engine(db, cloud: cloud, manifest: manifest(policy))
        let encoded = try CKRecordMapping.record(from: ["id": .text("alpha"), "title": .text("theirs")],
            table: "items", rowKey: RowKeyDerivation.deterministicRowKey(from: "alpha"),
            hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName))
        await cloud.seed(record: encoded)
        let receipt = try await receiver.pull()
        let rows = try await db.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(rows.first?["title"] == .text("mine"))
        try await receiver.disable()
    }

    @Test func non_uuid_text_key_append_only_held_row_is_a_no_op() async throws {
        try await heldText(.appendOnly)
    }

    @Test func non_uuid_text_key_local_wins_held_row_is_a_no_op() async throws {
        try await heldText(.localWins)
    }

    @Test func absent_row_with_leftover_column_hlcs_is_created_whole() async throws {
        let target = try await storage()
        let id = UUID()
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(100), "body": clock(100)]),
            to: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: id)
        let encoded = try CKRecordMapping.record(from: ["id": .uuid(id), "title": .text("t"), "body": .text("b")],
            table: "items", rowKey: id, hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName),
            columnHLCs: ColumnHLCMap(entries: ["body": clock(300)]))
        let receiver = CloudKitSyncEngine(containerIdentifier: nil)
        try await receiver.stateActor.applyInbound(CKRecordMapping.decode(encoded),
            syncedTable: SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW), storage: target)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["title"] == .text("t"))
        #expect(rows.first?["body"] == .text("b"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: id)
        #expect(stamps.entries == ["body": clock(300)])
    }

    @Test func held_row_read_failure_is_not_a_refusal() async throws {
        let target = try await storage()
        let id = UUID()
        _ = try await target.rowStore.insert(table: "items", values: ["id": .uuid(id), "title": .text("mine"), "body": .text("old")])
        let incoming = SyncRecord(table: "items", event: .update, rowKey: id,
            values: SyncValueMap(["id": .uuid(id), "title": .text("theirs"), "body": .text("new")]),
            hlc: clock(300), schemaVersion: 1, kitID: "TestKit", columnHLCs: ColumnHLCMap(entries: ["body": clock(300)]))
        try await PendingSkewQueue.enqueue(incoming, to: target, sideTable: "_ck_pending_skew", now: Date(timeIntervalSince1970: 1))
        let probe = CloudKitRowOpProbeStorage(base: target, refusing: [.init(table: "items", op: .query)], answering: .constraintViolation)
        let cloud = CloudZoneFake()
        let receiver = try await engine(probe, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        #expect(try await SkewReplay.countHeld(from: target, sideTable: "_ck_pending_skew") == 1)
        #expect(probe.log.calls(on: "items").contains(.init(table: "items", op: .query)))
        let encoded = try CKRecordMapping.record(from: ["id": .uuid(id), "title": .text("theirs"), "body": .text("new")],
            table: "items", rowKey: id, hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName),
            columnHLCs: ColumnHLCMap(entries: ["body": clock(300)]))
        await cloud.seed(record: encoded)
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 1)
        #expect(receipt.pulled == 0)
        #expect(rows.first?["title"] == .text("mine"))
        #expect(rows.first?["body"] == .text("old"))
        #expect(try await SkewReplay.countHeld(from: target, sideTable: "_ck_pending_skew") == 1)
        try await receiver.disable()
    }

    @Test func malformed_column_hlc_map_is_refused_not_omitted() throws {
        let garbage = try record()
        garbage["moot_sync_column_hlcs"] = Data("garbage".utf8) as NSData
        #expect(throws: SyncError.self) { try CKRecordMapping.decode(garbage) }

        let wrongType = try record()
        wrongType["moot_sync_column_hlcs"] = "not data" as NSString
        #expect(throws: SyncError.self) { try CKRecordMapping.decode(wrongType) }
    }

    @Test func ck_record_carries_empty_column_hlc_map() throws {
        let encoded = try record(columnHLCs: ColumnHLCMap())
        let decoded = try CKRecordMapping.decode(encoded)
        #expect(encoded["moot_sync_column_hlcs"] != nil)
        #expect(decoded.columnHLCs == ColumnHLCMap())
    }
}
