// CommitNotificationStorageFixtures.swift
// CommitNotificationTests setup: the storages, rows and the rollback error.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

struct CommitNotificationRolledBack: Error {}

extension CommitNotificationTests {

    func makeStorage(_ backend: GateBackend) async throws -> any Storage {
        switch backend {
        case .sqlite:
            let dir = try PersistenceScratchDirectory.directory("commit-notification")
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("n.sqlite"), busyTimeout: 5)))
            try await storage.open(schema: Self.schema)
            return storage
        case .inMemory:
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await storage.open(schema: Self.schema)
            return storage
        }
    }

    func insert(_ storage: any Storage, _ id: UUID) async throws {
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("v")])
    }

    /// A SQLite storage holding a dataset with text primary key `k` and value
    /// column `v`, and the id that names the dataset.
    func makeDatasetStorage() async throws -> (any Storage, UUID) {
        let storage = try await makeStorage(.sqlite)
        let id = UUID()
        try await storage.datasetStore.createDataset(
            id: id,
            schema: DatasetSchema(columns: [.text("k"), .text("v")], primaryKeyColumn: "k"),
            indexes: [])
        return (storage, id)
    }

    /// One `k`/`v` row per key, with the value `"v"`.
    func datasetRows(_ keys: [String]) -> [[String: TypedValue]] {
        keys.map { key in ["k": TypedValue.text(key), "v": TypedValue.text("v")] }
    }
}
