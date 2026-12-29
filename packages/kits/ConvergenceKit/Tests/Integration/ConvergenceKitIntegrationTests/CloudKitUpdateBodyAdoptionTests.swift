// Integration (rule 11): these tests open real SQLite stores; the five that call `outbound` also poll the real outbox on a ContinuousClock with Task.sleep until the observer enqueues.
import Foundation
import Testing
import CloudKit
import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import ConvergenceKitCloudKitTestSupport

@Suite struct CloudKitUpdateBodyAdoptionTests {
    @Test func update_stamps_only_changed_columns() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        let entry = try await outbound(db, id: id, title: "new", body: "body", changedColumns: ["title"])
        let bodyData = try #require(entry.valuesData)
        #expect(try JSONDecoder().decode(SyncValueMap.self, from: bodyData).asTypedValues == values(id, "new", "body"))
        let colData = try #require(entry.columnHLCsData)
        let cols = try JSONDecoder().decode(ColumnHLCMap.self, from: colData)
        #expect(Set(cols.entries.keys) == ["title"])
        try await sender.disable(); await db.close()
    }

    @Test func update_body_forwards_like_insert() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC, excluded: ["score"], encrypted: true))
        _ = try await outbound(db, id: id, title: "old", body: "body",
            event: .insert, changedColumns: ["id", "title", "body", "sealed", "score"])
        _ = try await sender.push()
        let inserted = try #require(await cloud.allDataRecords().first)
        let insertDecoded = try CKRecordMapping.decode(inserted)
        #expect(inserted["score"] == nil)
        #expect(inserted["sealed"] == nil)
        #expect(inserted.encryptedValues["sealed"] as? Data == Data([0, 255, 7]))
        _ = try await outbound(db, id: id, title: "new", body: "body", changedColumns: ["title"])
        _ = try await sender.push()
        let changed = try #require(await cloud.allDataRecords().first)
        let updateDecoded = try CKRecordMapping.decode(changed)
        #expect(changed["score"] == nil)
        #expect(changed["sealed"] == nil)
        #expect(changed.encryptedValues["sealed"] as? Data == Data([0, 255, 7]))
        #expect(Set(insertDecoded.values.keys) == Set(updateDecoded.values.keys))
        try await sender.disable(); await db.close()
    }

    @Test func coalesced_updates_keep_both_changed_columns_stamped() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "old"))
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        let first = try await outbound(db, id: id, title: "old", body: "new", changedColumns: ["body"])
        let firstMap = try JSONDecoder().decode(ColumnHLCMap.self, from: #require(first.columnHLCsData))
        let bodyHLC = try #require(firstMap.entries["body"])
        let second = try await outbound(db, id: id, title: "new", body: "new", changedColumns: ["title"])
        let map = try JSONDecoder().decode(ColumnHLCMap.self, from: #require(second.columnHLCsData))
        #expect(Set(map.entries.keys) == ["title", "body"])
        #expect(map.entries["body"] == bodyHLC)
        #expect(try await OutboxStore.readBatch(from: db).count == 1)
        try await sender.disable(); await db.close()
    }

    @Test func uuid_text_key_update_round_trip() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try await sqlite(dir.appendingPathComponent("source"))
        let target = try await sqlite(dir.appendingPathComponent("target"))
        let id = UUID().uuidString
        _ = try await source.rowStore.insert(table: "items", values: values(id, "old", "body"))
        _ = try await target.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let cloud = CloudZoneFake()
        let sender = try await engine(source, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let receiver = try await engine(target, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let entry = try await outbound(source, id: id, title: "new", body: "body", changedColumns: ["title"])
        #expect(entry.rowKey == id)
        _ = try await sender.push()
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(rows.count == 1)
        #expect(rows.first?["title"] == .text("new"))
        try await sender.disable(); try await receiver.disable()
        await source.close(); await target.close()
    }

    @Test func non_uuid_text_key_update_round_trip() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try await sqlite(dir.appendingPathComponent("source"))
        let target = try await sqlite(dir.appendingPathComponent("target"))
        _ = try await source.rowStore.insert(table: "items", values: values("alpha", "v1", "body"))
        _ = try await target.rowStore.insert(table: "items", values: values("alpha", "v1", "body"))
        let cloud = CloudZoneFake()
        let sender = try await engine(source, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let receiver = try await engine(target, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let entry = try await outbound(source, id: "alpha", title: "v2", body: "body", changedColumns: ["title"])
        let key = RowKeyDerivation.deterministicRowKey(from: "alpha")
        #expect(entry.rowKey == key.uuidString)
        let payload = try #require(entry.valuesData)
        #expect(try JSONDecoder().decode(SyncValueMap.self, from: payload).asTypedValues["id"] == .text("alpha"))
        _ = try await sender.push()
        let delivered = try #require(await cloud.allDataRecords().first)
        let decoded = try CKRecordMapping.decode(delivered)
        #expect(decoded.rowKey == key)
        #expect(decoded.values["id"] == .text("alpha"))
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(rows.count == 1)
        #expect(rows.first?["title"] == .text("v2"))
        try await sender.disable(); try await receiver.disable()
        await source.close(); await target.close()
    }

    @Test func field_lww_partial_apply_keeps_not_null_columns() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let target = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            encryptionConfig: .plaintext))
        try await target.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [
                ColumnDeclaration(name: "id", type: .text, nullable: false),
                ColumnDeclaration(name: "title", type: .text, nullable: false),
                ColumnDeclaration(name: "body", type: .text, nullable: false)
            ], primaryKey: ["id"])
        ]))
        let id = UUID().uuidString
        let key = RowKeyDerivation.deterministicRowKey(from: id)
        _ = try await target.rowStore.insert(table: "items", values: [
            "id": .text(id), "title": .text("peer"), "body": .text("old")
        ])
        let cloud = CloudZoneFake()
        let receiver = try await engine(target, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(200), "body": clock(100)]),
            to: target, sideTable: "_ck_sync_meta_cols", tableName: "items", primaryKey: key)
        let incoming = try CKRecordMapping.record(
            from: ["id": .text(id), "title": .text("stale"), "body": .text("new")],
            table: "items", rowKey: key, hlc: clock(300).asHLC, schemaVersion: 1, kitID: "TestKit",
            zone: CKRecordZone.ID(zoneName: "test", ownerName: CKCurrentUserDefaultName),
            columnHLCs: ColumnHLCMap(entries: ["body": clock(300)]))
        await cloud.seed(record: incoming)
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(rows.first?["title"] == .text("peer"))
        #expect(rows.first?["body"] == .text("new"))
        try await receiver.disable()
        await target.close()
    }
}
