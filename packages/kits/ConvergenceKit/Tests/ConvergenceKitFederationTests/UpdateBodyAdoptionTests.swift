import Foundation
import Testing
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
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

    private func pull(_ record: SyncRecord, policy: ConflictPolicy, held: Bool) async throws -> (any Storage, SyncReceipt) {
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay)
        let receiver = FederationSyncEngine(relay: relay)
        let source = try await storage()
        let target = try await storage()
        if held {
            _ = try await target.rowStore.insert(table: "items", values: ["id": .text("alpha"), "title": .text("mine"), "body": .text("old")])
        }
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)
        ])
        try await sender.enable(manifest: manifest, storage: source)
        try await receiver.enable(manifest: manifest, storage: target)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        let identity = await sender.identity
        let payload = try JSONEncoder().encode([record])
        let bytes = envelopeSigningBytes(senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch,
                                         payload: payload, hlc: record.hlc)
        try relay.send(to: await receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try identity.sign(bytes), hlc: record.hlc))
        let receipt = try await receiver.pull()
        try await sender.disable()
        try await receiver.disable()
        return (target, receipt)
    }

    private func heldRow(_ policy: ConflictPolicy) async throws {
        let (target, receipt) = try await pull(record("alpha", title: "theirs", body: "new"), policy: policy, held: true)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 0)
        #expect(receipt.pulled == 1)
        #expect(rows.first?["title"] == .text("mine"))
    }

    @Test func non_uuid_text_key_append_only_held_row_is_a_no_op() async throws {
        try await heldRow(.appendOnly)
    }

    @Test func non_uuid_text_key_local_wins_held_row_is_a_no_op() async throws {
        try await heldRow(.localWins)
    }

    @Test func absent_row_created_whole_with_only_changed_column_stamped() async throws {
        let id = UUID().uuidString
        let map = ColumnHLCMap(entries: ["body": clock(300)])
        let (target, receipt) = try await pull(record(id, title: "whole", body: "new", map: map), policy: .fieldLevelLWW, held: false)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.pulled == 1)
        #expect(rows.first?["title"] == .text("whole"))
        #expect(rows.first?["body"] == .text("new"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: RowKeyDerivation.deterministicRowKey(from: id))
        #expect(stamps == map)
    }

    private func manifest(_ policy: ConflictPolicy, excluded: Set<String> = []) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy, excludedColumns: excluded)
        ])
    }

    @Test func concurrent_peer_edit_survives_full_body_update() async throws {
        let target = try await storage()
        let id = UUID().uuidString
        let key = RowKeyDerivation.deterministicRowKey(from: id)
        _ = try await target.rowStore.insert(table: "items", values: ["id": .text(id), "title": .text("peer"), "body": .text("old")])
        try await FederationStateActor.ensureFedSyncMetaTable(storage: target)
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(200), "body": clock(100)]), to: target,
            sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: key)
        let engine = FederationSyncEngine()
        try await engine.stateActor.applyInbound(record(id, title: "stale", body: "new", map: ColumnHLCMap(entries: ["body": clock(300)])),
            syncedTable: SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW), storage: target)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(rows.first?["title"] == .text("peer"))
        #expect(rows.first?["body"] == .text("new"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: key)
        #expect(stamps.entries["title"] == clock(200))
    }

    @Test func absent_row_with_leftover_column_hlcs_is_created_whole() async throws {
        let target = try await storage()
        try await FederationStateActor.ensureFedSyncMetaTable(storage: target)
        let id = UUID().uuidString
        let key = RowKeyDerivation.deterministicRowKey(from: id)
        try await ColumnHLCStore.writeAll(map: ColumnHLCMap(entries: ["title": clock(100), "body": clock(100)]),
            to: target, sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: key)
        let engine = FederationSyncEngine()
        let incoming = record(id, title: "t", body: "b", map: ColumnHLCMap(entries: ["body": clock(300)]))
        try await engine.stateActor.applyInbound(incoming,
            syncedTable: SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .fieldLevelLWW), storage: target)
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["title"] == .text("t"))
        #expect(rows.first?["body"] == .text("b"))
        let stamps = try await ColumnHLCStore.readAll(from: target, sideTable: "_fed_sync_meta_cols", tableName: "items", primaryKey: key)
        #expect(stamps.entries == ["body": clock(300)])
    }

    @Test func held_row_read_failure_is_not_a_refusal() async throws {
        let target = try await storage()
        let id = UUID().uuidString
        _ = try await target.rowStore.insert(table: "items", values: ["id": .text(id), "title": .text("mine"), "body": .text("old")])
        try await FederationStateActor.ensureFedSyncMetaTable(storage: target)
        let incoming = record(id, title: "theirs", body: "new", map: ColumnHLCMap(entries: ["body": clock(300)]))
        try await PendingSkewQueue.enqueue(incoming, to: target, sideTable: FederationSyncEngine.pendingSkewTable, now: Date(timeIntervalSince1970: 1))
        let probe = RowOpProbeStorage(base: target, refusing: [.init(table: "items", op: .query)], answering: .constraintViolation)
        let relay = FederationRelay()
        let sender = FederationSyncEngine(relay: relay), receiver = FederationSyncEngine(relay: relay)
        try await receiver.enable(manifest: manifest(.fieldLevelLWW), storage: probe)
        #expect(try await SkewReplay.countHeld(from: target, sideTable: FederationSyncEngine.pendingSkewTable) == 1)
        #expect(probe.log.observations.contains { $0.call == .init(table: "items", op: .query) && $0.transactionID != nil })
        let source = try await storage()
        try await sender.enable(manifest: manifest(.fieldLevelLWW), storage: source)
        try await sender.pair(with: receiver, family: HyperplaneFamilySpec(seed: 7))
        let identity = await sender.identity
        let payload = try JSONEncoder().encode([incoming])
        let bytes = envelopeSigningBytes(senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch,
                                         payload: payload, hlc: incoming.hlc)
        try relay.send(to: await receiver.identity.publicKey, message: SignedEnvelope(
            senderPublicKey: identity.publicKey, payloadKind: .syncRecordBatch, payload: payload,
            signature: try identity.sign(bytes), hlc: incoming.hlc))
        let receipt = try await receiver.pull()
        let rows = try await target.rowStore.query(table: "items", where: nil)
        #expect(receipt.conflicts == 1)
        #expect(receipt.pulled == 0)
        #expect(rows.first?["title"] == .text("mine"))
        #expect(rows.first?["body"] == .text("old"))
        #expect(try await SkewReplay.countHeld(from: target, sideTable: FederationSyncEngine.pendingSkewTable) == 1)
        try await sender.disable(); try await receiver.disable()
    }

    @Test func malformed_column_hlc_map_is_refused_not_omitted() throws {
        let encoded = try JSONEncoder().encode(record(UUID().uuidString, title: "a", body: "b"))
        var json = try #require(JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        json["columnHLCs"] = ["entries": 7]
        let malformed = try JSONSerialization.data(withJSONObject: json)
        #expect(throws: (any Error).self) { try JSONDecoder().decode(SyncRecord.self, from: malformed) }
    }
}
