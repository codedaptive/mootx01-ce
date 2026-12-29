// PostgreSQLTestDatabaseSet.swift

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL

/// The databases a multi-storage run (the conformance runner calls its
/// factory once per fixture group) creates, one per storage. `dropAll`
/// awaits every storage's close, then queues every database on the background
/// dropper without awaiting the DROPs.
public actor PostgreSQLTestDatabaseSet {
    private let base: String
    private var names: [String] = []
    private var storages: [PostgreSQLStorage] = []

    /// A set whose databases live on the server `base` names.
    public init(base: String) {
        self.base = base
    }

    /// A storage on a database of its own, registered for `dropAll`.
    public func makeStorage(poolSize: Int) async throws -> PostgreSQLStorage {
        let database = try await PostgreSQLTestDatabase.create(base: base)
        names.append(database.name)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: database.url, poolSize: poolSize)))
        storages.append(storage)
        return storage
    }

    /// Await every storage's close, then enqueue every drop and return
    /// without waiting for the background dropper to execute it.
    public func dropAll() async {
        for storage in storages { await storage.close() }
        storages.removeAll()
        for name in names { await PostgreSQLTestDatabaseDropper.shared.enqueueDrop(name: name, base: base) }
        names.removeAll()
    }
}
