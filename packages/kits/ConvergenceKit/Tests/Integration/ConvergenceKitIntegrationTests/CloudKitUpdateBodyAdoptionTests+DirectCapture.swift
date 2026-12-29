// CloudKitUpdateBodyAdoptionTests+DirectCapture.swift: integration (rule 11): these tests open real SQLite stores and read the real outbox once after `directOutbound` injects each capture into the engine, with no observer polling.
import Foundation
import Testing
import CloudKit
import ConvergenceKit
@testable import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import ConvergenceKitCloudKitTestSupport

extension CloudKitUpdateBodyAdoptionTests {
    @Test func update_stamps_only_changed_columns_direct_capture() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        let entry = try await directOutbound(db, engine: sender, id: id, title: "new", body: "body", changedColumns: ["title"])
        let bodyData = try #require(entry.valuesData)
        #expect(try JSONDecoder().decode(SyncValueMap.self, from: bodyData).asTypedValues == values(id, "new", "body"))
        let colData = try #require(entry.columnHLCsData)
        let cols = try JSONDecoder().decode(ColumnHLCMap.self, from: colData)
        #expect(Set(cols.entries.keys) == ["title"])
        try await sender.disable(); await db.close()
    }

    @Test func update_body_forwards_like_insert_direct_capture() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC, excluded: ["score"], encrypted: true))
        _ = try await directOutbound(db, engine: sender, id: id, title: "old", body: "body",
            event: .insert, changedColumns: ["id", "title", "body", "sealed", "score"])
        _ = try await sender.push()
        let inserted = try #require(await cloud.allDataRecords().first)
        let insertDecoded = try CKRecordMapping.decode(inserted)
        #expect(inserted["score"] == nil)
        #expect(inserted["sealed"] == nil)
        #expect(inserted.encryptedValues["sealed"] as? Data == Data([0, 255, 7]))
        _ = try await directOutbound(db, engine: sender, id: id, title: "new", body: "body", changedColumns: ["title"])
        _ = try await sender.push()
        let changed = try #require(await cloud.allDataRecords().first)
        let updateDecoded = try CKRecordMapping.decode(changed)
        #expect(changed["score"] == nil)
        #expect(changed["sealed"] == nil)
        #expect(changed.encryptedValues["sealed"] as? Data == Data([0, 255, 7]))
        #expect(Set(insertDecoded.values.keys) == Set(updateDecoded.values.keys))
        try await sender.disable(); await db.close()
    }

    @Test func coalesced_updates_keep_both_changed_columns_stamped_direct_capture() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir), id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "old"))
        let cloud = CloudZoneFake()
        let sender = try await engine(db, cloud: cloud, manifest: manifest(.fieldLevelLWW))
        let first = try await directOutbound(db, engine: sender, id: id, title: "old", body: "new", changedColumns: ["body"])
        let firstMap = try JSONDecoder().decode(ColumnHLCMap.self, from: #require(first.columnHLCsData))
        let bodyHLC = try #require(firstMap.entries["body"])
        let second = try await directOutbound(db, engine: sender, id: id, title: "new", body: "new", changedColumns: ["title"])
        let map = try JSONDecoder().decode(ColumnHLCMap.self, from: #require(second.columnHLCsData))
        #expect(Set(map.entries.keys) == ["title", "body"])
        #expect(map.entries["body"] == bodyHLC)
        #expect(try await OutboxStore.readBatch(from: db).count == 1)
        try await sender.disable(); await db.close()
    }

    @Test func uuid_text_key_update_round_trip_direct_capture() async throws {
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
        let entry = try await directOutbound(source, engine: sender, id: id, title: "new", body: "body", changedColumns: ["title"])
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

    @Test func non_uuid_text_key_update_round_trip_direct_capture() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try await sqlite(dir.appendingPathComponent("source"))
        let target = try await sqlite(dir.appendingPathComponent("target"))
        _ = try await source.rowStore.insert(table: "items", values: values("alpha", "v1", "body"))
        _ = try await target.rowStore.insert(table: "items", values: values("alpha", "v1", "body"))
        let cloud = CloudZoneFake()
        let sender = try await engine(source, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let receiver = try await engine(target, cloud: cloud, manifest: manifest(.lastWriterWinsByHLC))
        let entry = try await directOutbound(source, engine: sender, id: "alpha", title: "v2", body: "body", changedColumns: ["title"])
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
}
