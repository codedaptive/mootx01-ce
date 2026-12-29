// FedDropByKeyTests+Fixtures.swift: the suite's InMemory storage, outbox entry builder and queue helper.
// They are members, not file-scope functions, because other files of this target declare makeStorage and
// makeEntry, and queue calls makeEntry.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension FedDropByKeyTests {
    /// InMemory storage with an `items` table and the Federation side schema.
    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"]),
            ]
        ))
        try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        return storage
    }

    /// A Federation outbox entry for (`tableName`, `rowKey`), with `rowKey` stored exactly as given.
    func makeEntry(tableName: String, rowKey: String, time: Int64 = 1_000) -> FedOutboxEntry {
        let hlc = HLC(physicalTime: time, logicalCount: 0, nodeID: 1)
        return FedOutboxEntry(
            id: UUID(),
            tableName: tableName,
            rowKey: rowKey,
            hlcWireBytes: Data(hlc.wireBytes),
            payload: Data("payload".utf8),
            enqueuedAt: "2026-01-01T00:00:00Z"
        )
    }

    /// Queue an outbox entry for (`tableName`, `rowKey`).
    func queue(_ storage: any Storage, tableName: String, rowKey: String) async throws {
        try await FedOutboxStore.append(
            entry: makeEntry(tableName: tableName, rowKey: rowKey), to: storage, table: FederationSyncEngine.outboxTable)
    }
}
