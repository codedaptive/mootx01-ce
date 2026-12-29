// CloudKitUpdateBodyAdoptionTests+Setup.swift: shared test setup for CloudKitUpdateBodyAdoptionTests: the SQLite store, row values, manifest, engine and HLC builders, and the polled (`outbound`) and direct (`directOutbound`) outbox captures.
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
    func sqlite(_ dir: URL) async throws -> any Storage {
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let db = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5), encryptionConfig: .plaintext))
        try await db.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id"), .text("title"), .text("body"), .blob("sealed"), .int("score")], primaryKey: ["id"])
        ]))
        return db
    }

    func values(_ id: String, _ title: String, _ body: String) -> [String: TypedValue] {
        ["id": .text(id), "title": .text(title), "body": .text(body), "sealed": .blob(Data([0, 255, 7])), "score": .int(42)]
    }

    func manifest(_ policy: ConflictPolicy, excluded: Set<String> = [], encrypted: Bool = false) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "test", tables: [
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy, excludedColumns: excluded)
        ], encryptedContentColumns: encrypted ? ["items": ["sealed"]] : [:])
    }

    func engine(_ db: any Storage, cloud: CloudZoneFake, manifest: SyncManifest) async throws -> CloudKitSyncEngine {
        let result = CloudKitSyncEngine(containerIdentifier: nil)
        await result.stateActor.setTestDatabase(cloud)
        try await result.enable(manifest: manifest, storage: db)
        await result.stateActor.detachDrainDebouncer()
        return result
    }

    func outbound(_ db: any Storage, id: String, title: String, body: String,
                          event: StorageEvent = .update, changedColumns: Set<String>) async throws -> OutboxEntry {
        if event == .insert {
            _ = try await db.rowStore.insert(table: "items", values: values(id, title, body))
        } else {
            _ = try await db.rowStore.update(table: "items",
                values: values(id, title, body).filter { changedColumns.contains($0.key) },
                where: .eq(Column(table: "items", name: "id"), .text(id)))
        }
        // CloudKit has no observer-drain seam, so real-path tests poll;
        // the deadline only bounds a failure, not successful capture.
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        while true {
            let batch = try await OutboxStore.readBatch(from: db)
            if let matching = try batch.first(where: { entry in
                let captured = try JSONDecoder().decode(SyncValueMap.self, from: #require(entry.valuesData)).asTypedValues
                return captured["title"] == .text(title) && captured["body"] == .text(body)
            }) {
                return matching
            }
            guard ContinuousClock.now < deadline else {
                throw SyncError.transportFailure(detail: "observer did not enqueue expected body")
            }
            try await Task.sleep(for: .milliseconds(10))
        }
    }

    func clock(_ value: Int64) -> PackedHLC {
        PackedHLC(HLC(physicalTime: value, logicalCount: 0, nodeID: 1))
    }

    func directOutbound(_ db: any Storage, engine: CloudKitSyncEngine, id: String, title: String, body: String,
                                event: StorageEvent = .update, changedColumns: Set<String>) async throws -> OutboxEntry {
        // Inject the full post-write row without a row-store write that could capture it twice.
        await engine.stateActor.recordOutbound(TableChange(
            table: "items", event: event, rowKey: RowKeyDerivation.deterministicRowKey(from: id),
            values: values(id, title, body), changedColumns: changedColumns))
        let batch = try await OutboxStore.readBatch(from: db)
        let matching = try batch.first { entry in
            let captured = try JSONDecoder().decode(SyncValueMap.self, from: #require(entry.valuesData)).asTypedValues
            return captured["title"] == .text(title) && captured["body"] == .text(body)
        }
        return try #require(matching)
    }
}
