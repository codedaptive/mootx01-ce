import Foundation
import Testing
import ConvergenceKit
import ConvergenceKitFederation
import ConvergenceKitFederationTestSupport
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("Federation observer drain")
struct FederationObserverDrainTests {
    private func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit", version: 1,
            tables: ["items", "other", "third", "inbound"].map { name in
                TableDeclaration(
                    name: name, columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                    primaryKey: ["id"]
                )
            }
        ))
        return storage
    }

    private func manifest(_ tables: [SyncedTable] = [
        SyncedTable(name: "items", primaryKeyColumn: "id")
    ]) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "zone-test", tables: tables)
    }

    private func marker(_ table: String = "items", id: UUID) -> FederationDrainMarker {
        FederationDrainMarker(table: table, row: [
            "id": .uuid(id), "note": .text("marker"), "flags": .bitmap(0)
        ])
    }

    private func plantEntry(_ storage: any Storage, id: UUID) async throws -> FedOutboxEntry {
        let entry = FedOutboxEntry(
            id: UUID(), tableName: "items", rowKey: id.uuidString.lowercased(),
            hlcWireBytes: Data(HLC.zero.wireBytes), payload: Data("existing".utf8),
            enqueuedAt: "2026-01-01T00:00:00Z"
        )
        try await FedOutboxStore.append(entry: entry, to: storage, table: FederationSyncEngine.outboxTable)
        return entry
    }

    private func assertUnchanged(_ storage: any Storage, entry: FedOutboxEntry) async throws {
        let batch = try await FedOutboxStore.readBatch(from: storage, table: FederationSyncEngine.outboxTable)
        let remaining = try #require(batch.count == 1 ? batch.first : nil)
        #expect(remaining.id == entry.id)
        #expect(remaining.tableName == entry.tableName)
        #expect(remaining.rowKey == entry.rowKey)
        #expect(remaining.hlcWireBytes == entry.hlcWireBytes)
        #expect(remaining.payload == entry.payload)
        #expect(remaining.enqueuedAt == entry.enqueuedAt)
        for table in ["items", "other", "third", "inbound"] {
            #expect(try await storage.rowStore.count(table: table, where: nil) == 0)
        }
    }

    /// A returned write precedes the marker in the worker; in-flight writes are not covered.
    @Test func drainWaitReturnsAfterEveryEarlierChangeIsQueued() async throws {
        let storage = try await makeStorage()
        let manifest = manifest()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest, storage: storage)
        defer { Task { try? await engine.disable() } }
        let ids = [UUID(), UUID(), UUID()]
        for id in ids {
            _ = try await storage.rowStore.upsert(
                table: "items", values: ["id": .uuid(id), "note": .text("earlier"), "flags": .bitmap(0)],
                conflictColumns: ["id"]
            )
        }
        let markerID = UUID()
        try await FederationObserverDrain.wait(storage: storage, manifest: manifest, markers: [marker(id: markerID)])
        let batch = try await FedOutboxStore.readBatch(from: storage, table: FederationSyncEngine.outboxTable)
        #expect(batch.count == 3)
        #expect(Set(batch.map { $0.rowKey.lowercased() }) == Set(ids.map { $0.uuidString.lowercased() }))
        #expect(batch.allSatisfy { $0.tableName == "items" && $0.rowKey.lowercased() != markerID.uuidString.lowercased() })
        #expect(try await storage.rowStore.count(table: "items", where: .eq(
            Column(table: "items", name: "id"), .uuid(markerID))) == 1)
    }

    /// One wait drains prior writes on every push-eligible table and removes both markers.
    @Test func drainWaitDrainsEveryPushEligibleTable() async throws {
        let storage = try await makeStorage()
        let manifest = manifest([
            SyncedTable(name: "items", primaryKeyColumn: "id"),
            SyncedTable(name: "other", direction: .pushOnly, primaryKeyColumn: "id"),
            SyncedTable(name: "inbound", direction: .pullOnly, primaryKeyColumn: "id")
        ])
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest, storage: storage)
        defer { Task { try? await engine.disable() } }
        let priorWrites = [("items", [UUID(), UUID()]), ("other", [UUID(), UUID(), UUID()])]
        for (table, ids) in priorWrites {
            for id in ids {
                _ = try await storage.rowStore.upsert(
                    table: table, values: ["id": .uuid(id), "note": .text("earlier"), "flags": .bitmap(0)],
                    conflictColumns: ["id"]
                )
            }
        }
        let itemsMarkerID = UUID()
        let otherMarkerID = UUID()
        try await FederationObserverDrain.wait(storage: storage, manifest: manifest, markers: [
            marker("items", id: itemsMarkerID), marker("other", id: otherMarkerID)
        ])
        let batch = try await FedOutboxStore.readBatch(from: storage, table: FederationSyncEngine.outboxTable)
        #expect(batch.count == 5)
        for (table, ids) in priorWrites {
            let entries = batch.filter { $0.tableName == table }
            #expect(entries.count == ids.count)
            #expect(Set(entries.map { $0.rowKey.lowercased() }) == Set(ids.map { $0.uuidString.lowercased() }))
        }
        #expect(batch.allSatisfy {
            $0.rowKey.lowercased() != itemsMarkerID.uuidString.lowercased()
                && $0.rowKey.lowercased() != otherMarkerID.uuidString.lowercased()
        })
    }

    /// Missing push-eligible tables are refused first, in manifest order, without writes.
    @Test func drainWaitRefusesAManifestTableWithoutAMarker() async throws {
        let storage = try await makeStorage()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(), storage: storage)
        try await engine.disable()
        let queued = try await plantEntry(storage, id: UUID())
        let tables = [
            SyncedTable(name: "items", primaryKeyColumn: "id"),
            SyncedTable(name: "inbound", direction: .pullOnly, primaryKeyColumn: "id"),
            SyncedTable(name: "other", primaryKeyColumn: "id"),
            SyncedTable(name: "third", primaryKeyColumn: "id")
        ]
        let invalid = FederationDrainMarker(table: "items", row: ["id": .text("not-a-uuid")])
        await #expect(throws: FederationObserverDrainError.missingMarker(table: "other")) {
            try await FederationObserverDrain.wait(storage: storage, manifest: manifest(tables), markers: [invalid])
        }
        try await assertUnchanged(storage, entry: queued)
    }

    /// A non-UUID key is refused before writes, even when another marker is already queued.
    @Test func drainWaitRefusesANonUUIDMarkerKey() async throws {
        let storage = try await makeStorage()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(), storage: storage)
        try await engine.disable()
        let queuedID = UUID()
        let queued = try await plantEntry(storage, id: queuedID)
        let tables = [SyncedTable(name: "items", primaryKeyColumn: "id"),
                      SyncedTable(name: "other", primaryKeyColumn: "id")]
        let invalid = FederationDrainMarker(table: "other", row: ["id": .text("not-a-uuid")])
        await #expect(throws: FederationObserverDrainError.markerKeyNotUUID(table: "other")) {
            try await FederationObserverDrain.wait(storage: storage, manifest: manifest(tables),
                                                   markers: [marker(id: queuedID), invalid])
        }
        try await assertUnchanged(storage, entry: queued)
    }

    /// A queued key in the other UUID spelling is refused without changing rows or outbox.
    @Test func drainWaitRefusesAMarkerKeyAlreadyQueued() async throws {
        let storage = try await makeStorage()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(), storage: storage)
        try await engine.disable()
        let queuedID = UUID()
        let queued = try await plantEntry(storage, id: queuedID)
        await #expect(throws: FederationObserverDrainError.markerAlreadyQueued(table: "items")) {
            try await FederationObserverDrain.wait(storage: storage, manifest: manifest(), markers: [marker(id: queuedID)])
        }
        try await assertUnchanged(storage, entry: queued)
    }

    /// Without an observer, an unshipped marker reaches the bounded timeout.
    @Test func drainWaitTimesOutWhenTheMarkerIsNotShipped() async throws {
        let storage = try await makeStorage()
        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest(), storage: storage)
        try await engine.disable()
        let markerID = UUID()
        await #expect(throws: FederationObserverDrainError.timedOut(table: "items")) {
            try await FederationObserverDrain.wait(storage: storage, manifest: manifest(),
                                                   markers: [marker(id: markerID)], timeout: .milliseconds(200))
        }
        #expect(try await storage.rowStore.count(table: "items", where: .eq(
            Column(table: "items", name: "id"), .uuid(markerID))) == 1)
        #expect(try await FedOutboxStore.readBatch(from: storage, table: FederationSyncEngine.outboxTable).isEmpty)
    }
}
