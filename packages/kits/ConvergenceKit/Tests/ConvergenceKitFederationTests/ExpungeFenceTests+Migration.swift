// ExpungeFenceTests+Migration.swift: opening refuses a v7 store without adding the fence.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite

extension FederationExpungeFenceTests {

    @Test func expunge_fence_ensure_refuses_older_store_unchanged() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: directory.appendingPathComponent("store.sqlite"), busyTimeout: 5.0)
        ))
        try await storage.open(schema: fixtureSchema)
        let current = FederationStateActor.fedSyncSchemaDeclaration
        let beforeFence = SchemaDeclaration(
            kitID: current.kitID,
            version: 7,
            tables: current.tables.filter { $0.name != fenceTable }
        )
        try await storage.migrate(to: beforeFence)
        let entry = try queuedEntry(key: UUID(), note: "pre-upgrade")
        _ = try await storage.rowStore.insert(table: outboxTable, values: [
            "id": .uuid(entry.id),
            "table_name": .text(entry.tableName),
            "row_key": .text(entry.rowKey),
            "hlc_wire": .blob(entry.hlcWireBytes),
            "payload": .blob(entry.payload),
            "enqueued_at": .text(entry.enqueuedAt),
        ])

        await #expect(throws: StorageError.frozenSchemaRequiresMigration(
            kitID: "ConvergenceKitFederation", storedVersion: 7, declaredVersion: 8
        )) {
            try await FederationStateActor.ensureFedSyncMetaTable(storage: storage)
        }
        #expect(try await storage.currentSchemaVersion(for: "ConvergenceKitFederation") == 7)
        #expect(try await !storage.tableExists("_fed_outbound_fence"))
        #expect(try await FedOutboxStore.readBatch(from: storage, table: outboxTable).map(\.payload) == [entry.payload])
        await storage.close()
    }
}
