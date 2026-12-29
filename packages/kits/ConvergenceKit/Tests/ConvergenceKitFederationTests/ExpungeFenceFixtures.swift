// ExpungeFenceFixtures.swift: the expunge fence tests' table names, schema, rollback error and row builders.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite

let fenceTable = FederationSyncEngine.outboundFenceTable
let outboxTable = FederationSyncEngine.outboxTable

/// Two application tables and the Federation side schema, ensured on each storage.
let fixtureSchema = SchemaDeclaration(
    kitID: "TestKit",
    version: 1,
    tables: ["items", "other"].map { name in
        TableDeclaration(
            name: name,
            columns: [.uuid("id"), .text("note"), .bitmap("flags")],
            primaryKey: ["id"]
        )
    }
)

/// The error a transaction block throws to force a rollback.
struct ExpungeFenceRollback: Error {}

/// SQLite storage at `url`, with the same schema and side schema as `makeStorage`.
func openSQLite(_ url: URL, estateID: UUID) async throws -> any Storage {
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)
    ))
    try await storage.open(schema: fixtureSchema)
    try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
    return storage
}

/// Upserts one `items` row (or a row of `table`) through `storage`.
func writeItem(_ storage: any Storage, id: UUID, note: String, table: String = "items") async throws {
    _ = try await storage.rowStore.upsert(
        table: table,
        values: ["id": .uuid(id), "note": .text(note), "flags": .bitmap(0)],
        conflictColumns: ["id"]
    )
}

/// A queued outbound entry for row `key` of `table`, whose payload is one JSON-encoded
/// `SyncRecord`. `spelling` is the stored row key; Swift stores the uppercase form by default.
func queuedEntry(
    table: String = "items",
    key: UUID,
    spelling: String? = nil,
    time: Int64 = 1_000,
    note: String = "queued"
) throws -> FedOutboxEntry {
    let hlc = HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
    let record = SyncRecord(
        table: table,
        event: .insert,
        rowKey: key,
        values: SyncValueMap(["id": .uuid(key), "note": .text(note), "flags": .bitmap(0)]),
        hlc: PackedHLC(hlc),
        schemaVersion: 1,
        kitID: "TestKit"
    )
    return FedOutboxEntry(
        id: UUID(),
        tableName: table,
        rowKey: spelling ?? key.uuidString,
        hlcWireBytes: Data(hlc.wireBytes),
        payload: try JSONEncoder().encode(record),
        enqueuedAt: "2026-01-01T00:00:00Z"
    )
}
