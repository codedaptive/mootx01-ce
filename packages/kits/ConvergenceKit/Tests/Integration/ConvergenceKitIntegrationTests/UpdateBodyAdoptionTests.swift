// Integration (rule 11): these tests open real SQLite stores; all but field_lww_partial_apply_keeps_not_null_columns wait on the real storage observer through FederationObserverDrain.wait.
import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import ConvergenceKitFederationTestSupport
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes

@Suite struct UpdateBodyAdoptionTests {
    private func clock(_ time: Int64) -> PackedHLC {
        PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1))
    }

    private func storage() async throws -> any Storage {
        let result = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await result.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("title"), .text("body")], primaryKey: ["id"])
        ]))
        return result
    }

    private func record(_ id: String, title: String, body: String, map: ColumnHLCMap? = nil) -> SyncRecord {
        SyncRecord(table: "items", event: .update, rowKey: RowKeyDerivation.deterministicRowKey(from: id),
                   values: SyncValueMap(["id": .text(id), "title": .text(title), "body": .text(body)]),
                   hlc: clock(300), schemaVersion: 1, kitID: "TestKit", columnHLCs: map)
    }

    private func sqlite(_ dir: URL) async throws -> any Storage {
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let db = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5), encryptionConfig: .plaintext))
        try await db.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("title"), .text("body"), .blob("sealed"), .int("score")], primaryKey: ["id"])
        ]))
        return db
    }

    private func values(_ id: String, _ title: String, _ body: String) -> [String: TypedValue] {
        ["id": .text(id), "title": .text(title), "body": .text(body), "sealed": .blob(Data([0, 255, 7])), "score": .int(42)]
    }

    private func outbound(_ db: any Storage, manifest: SyncManifest, title: String, body: String) async throws -> SyncRecord {
        // The marker orders earlier writes and is removed from the outbox by the drain.
        try await FederationObserverDrain.wait(storage: db, manifest: manifest, markers: [
            FederationDrainMarker(table: "items", row: values(UUID().uuidString, "drain-marker", "drain-marker"))
        ])
        let batch = try await FedOutboxStore.readBatch(from: db, table: FederationSyncEngine.outboxTable)
        let records = try batch.map { try JSONDecoder().decode(SyncRecord.self, from: $0.payload) }
        return try #require(records.first {
            $0.values?.asTypedValues["title"] == .text(title) && $0.values?.asTypedValues["body"] == .text(body)
        })
    }

    private func update(_ db: any Storage, id: String, column: String, value: String) async throws {
        _ = try await db.rowStore.update(table: "items", values: [column: .text(value)],
            where: .eq(Column(table: "items", name: "id"), .text(id)))
    }

    private func manifest(_ policy: ConflictPolicy, excluded: Set<String> = []) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy, excludedColumns: excluded)
        ])
    }

    @Test func update_stamps_only_changed_columns() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir)
        let id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(.fieldLevelLWW), storage: db)
        try await update(db, id: id, column: "title", value: "new")
        let got = try await outbound(db, manifest: manifest(.fieldLevelLWW), title: "new", body: "body")
        #expect(got.values?.asTypedValues == values(id, "new", "body"))
        #expect(Set(got.columnHLCs?.entries.keys ?? Dictionary<String, PackedHLC>().keys) == ["title"])
        try await engine.disable()
        await db.close()
    }

    @Test func update_body_forwards_like_insert() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir)
        let id = UUID().uuidString
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(.lastWriterWinsByHLC, excluded: ["score"]), storage: db)
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let inserted = try #require(try await outbound(db, manifest: manifest(.lastWriterWinsByHLC, excluded: ["score"]), title: "old", body: "body").values?.asTypedValues)
        try await update(db, id: id, column: "title", value: "new")
        let changed = try #require(try await outbound(db, manifest: manifest(.lastWriterWinsByHLC, excluded: ["score"]), title: "new", body: "body").values?.asTypedValues)
        #expect(inserted["score"] == nil && changed["score"] == nil)
        #expect(inserted["sealed"] == .blob(Data([0, 255, 7])))
        #expect(changed["sealed"] == inserted["sealed"])
        #expect(Set(inserted.keys) == Set(changed.keys))
        try await engine.disable()
        await db.close()
    }

    @Test func coalesced_updates_keep_both_changed_columns_stamped() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try await sqlite(dir)
        let id = UUID().uuidString
        _ = try await db.rowStore.insert(table: "items", values: values(id, "old", "old"))
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(.fieldLevelLWW), storage: db)
        try await update(db, id: id, column: "body", value: "new")
        let first = try await outbound(db, manifest: manifest(.fieldLevelLWW), title: "old", body: "new")
        let bodyHLC = try #require(first.columnHLCs?.entries["body"])
        try await update(db, id: id, column: "title", value: "new")
        let last = try await outbound(db, manifest: manifest(.fieldLevelLWW), title: "new", body: "new")
        let entries = try #require(last.columnHLCs?.entries)
        #expect(Set(entries.keys) == ["title", "body"])
        #expect(entries["body"] == bodyHLC)
        let titleHLC = try #require(entries["title"])
        #expect(bodyHLC < titleHLC)
        #expect(try await FedOutboxStore.readBatch(from: db, table: FederationSyncEngine.outboxTable).count == 1)
        try await engine.disable()
        await db.close()
    }

    @Test func uuid_text_key_update_round_trip() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try await sqlite(dir.appendingPathComponent("source"))
        let target = try await sqlite(dir.appendingPathComponent("target"))
        let id = UUID().uuidString
        _ = try await source.rowStore.insert(table: "items", values: values(id, "old", "body"))
        _ = try await target.rowStore.insert(table: "items", values: values(id, "old", "body"))
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(.lastWriterWinsByHLC), storage: source)
        try await receiver.enable(manifest: manifest(.lastWriterWinsByHLC), storage: target)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        try await update(source, id: id, column: "title", value: "new")
        let sent = try await outbound(source, manifest: manifest(.lastWriterWinsByHLC), title: "new", body: "body")
        #expect(sent.rowKey.uuidString == id)
        #expect(sent.values?.asTypedValues["id"] == .text(id))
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
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(.lastWriterWinsByHLC), storage: source)
        try await receiver.enable(manifest: manifest(.lastWriterWinsByHLC), storage: target)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        try await update(source, id: "alpha", column: "title", value: "v2")
        let sent = try await outbound(source, manifest: manifest(.lastWriterWinsByHLC), title: "v2", body: "body")
        #expect(sent.rowKey == RowKeyDerivation.deterministicRowKey(from: "alpha"))
        #expect(sent.values?.asTypedValues["id"] == .text("alpha"))
        _ = try await sender.push()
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
        _ = try await target.rowStore.insert(table: "items", values: [
            "id": .text(id), "title": .text("peer"), "body": .text("old")
        ])
        let source = try await storage()
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        try await sender.enable(manifest: manifest(.fieldLevelLWW), storage: source)
        try await receiver.enable(manifest: manifest(.fieldLevelLWW), storage: target)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(200), "body": clock(100)]),
            to: target, sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: RowKeyDerivation.deterministicRowKey(from: id))
        let incoming = record(id, title: "stale", body: "new", map: ColumnHLCMap(entries: ["body": clock(300)]))
        let identity = await sender.identity
        let payload = try JSONEncoder().encode([incoming])
        let bytes = envelopeSigningBytes(senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch,
                                         payload: payload, hlc: incoming.hlc)
        try relay.send(to: await receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try identity.sign(bytes), hlc: incoming.hlc))
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(rows.first?["title"] == .text("peer"))
        #expect(rows.first?["body"] == .text("new"))
        try await sender.disable(); try await receiver.disable()
        await target.close()
    }
}
