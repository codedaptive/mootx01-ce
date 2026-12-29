import PersistenceKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitConformance
import PersistenceKitTestSupport

@Suite(.persistenceScratchDirectory)
struct SQLiteLadderConformanceTests {
    private func makeRunner() -> ConformanceRunner {
        ConformanceRunner(backendName: "SQLite", marker: { storage, change in
            guard let storage = storage as? SQLiteStorage else {
                Issue.record("Unexpected conformance backend")
                return
            }
            let registry = await storage.backend.observerRegistry
            registry?.notify(change)
        }, migrate: { storage, schema in
            let durable = try #require(storage as? SQLiteStorage)
            try await migrateSchema(of: durable, to: schema, admission: mintSchemaUpgradeAdmission())
        }) {
            let file = PersistenceScratchDirectory.url("estate.sqlite")
            return try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: file)
            ))
        }
    }

    @Test func sqliteLadderConformance() async throws {
        try await makeRunner().runAll()
    }
}
