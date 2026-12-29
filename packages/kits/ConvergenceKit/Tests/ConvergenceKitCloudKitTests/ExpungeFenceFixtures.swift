// ExpungeFenceFixtures.swift: the setup helpers (storage, engine, manifest, writes, queued entries, fences) `CloudKitExpungeFenceTests` uses.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

/// SQLite storage at `url`, with the same schema and side schema as `makeStorage`.
func openSQLite(_ url: URL, estateID: UUID) async throws -> any Storage {
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)
    ))
    try await storage.open(schema: fixtureSchema)
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

/// A CloudKit engine over `storage` and `cloud`, enabled with `manifest`. Its background drain is
/// detached, so every push in a test is explicit.
func startEngine(_ storage: any Storage, cloud: CloudZoneFake, manifest: SyncManifest) async throws -> CloudKitSyncEngine {
    let engine = CloudKitSyncEngine(containerIdentifier: nil)
    await engine.stateActor.setTestDatabase(cloud)
    try await engine.enable(manifest: manifest, storage: storage)
    await engine.stateActor.detachDrainDebouncer()
    return engine
}

/// A manifest over `tables` in the fixture zone, optionally with an outbound authorizer.
func manifest(
    policy: ConflictPolicy = .lastWriterWinsByHLC,
    tables: [String] = ["items"],
    authorizer: (any OutboundSyncAuthorizing)? = nil
) -> SyncManifest {
    var built = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: TwoEstateFixture.manifest.zoneIdentifier,
        tables: tables.map { name in
            SyncedTable(name: name, direction: .bidirectional, primaryKeyColumn: "id", conflictPolicy: policy)
        }
    )
    built.outboundAuthorizer = authorizer
    return built
}

/// Upserts one row of `table` through `storage`.
func writeItem(_ storage: any Storage, id: UUID, title: String, table: String = "items") async throws {
    _ = try await storage.rowStore.upsert(
        table: table,
        values: ["id": .uuid(id), "title": .text(title)],
        conflictColumns: ["id"]
    )
}

/// A queued outbound entry for row `key` of `table`, with its values encoded as the observer
/// encodes them. `spelling` is the stored row key; Swift stores the uppercase form, the default.
func queuedEntry(
    table: String = "items",
    key: UUID,
    spelling: String? = nil,
    time: Int64 = 1_000,
    title: String = "queued"
) throws -> OutboxEntry {
    let hlc = HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
    let values = SyncValueMap(["id": .uuid(key), "title": .text(title)])
    return OutboxEntry(
        id: UUID(),
        tableName: table,
        rowKey: spelling ?? key.uuidString,
        event: .update,
        valuesData: try JSONEncoder().encode(values),
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: "2026-01-01T00:00:00Z"
    )
}

/// Appends `entry` through the storage overload, or through the transaction overload in a block.
func appendEntry(_ entry: OutboxEntry, to storage: any Storage, viaTransaction: Bool) async throws {
    if viaTransaction {
        try await storage.transaction(isolation: .serializable) { txn in
            try await OutboxStore.append(entry: entry, to: txn)
        }
    } else {
        try await OutboxStore.append(entry: entry, to: storage)
    }
}

/// Fences `keys` of `table` in one transaction, and returns the number of newly fenced keys.
func fence(_ storage: any Storage, table: String = "items", keys: [UUID]) async throws -> Int {
    try await storage.transaction(isolation: .serializable) { txn in
        try await OutboundFenceStore.fenceEntries(tableName: table, rowKeys: keys, in: txn, sideTable: fenceTable)
    }
}

/// The erasure: fences `keys` and drops their queued entries, in one transaction.
func expunge(
    _ storage: any Storage, table: String = "items", keys: [UUID]
) async throws -> (fenced: Int, dropped: Int) {
    try await storage.transaction(isolation: .serializable) { txn in
        let fenced = try await OutboundFenceStore.fenceEntries(
            tableName: table, rowKeys: keys, in: txn, sideTable: fenceTable)
        let dropped = try await OutboxStore.deleteEntries(tableName: table, rowKeys: keys, in: txn)
        return (fenced: fenced, dropped: dropped)
    }
}
