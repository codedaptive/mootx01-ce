@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite("CurrentSchemaVersionInTransactionTests", .persistenceScratchDirectory)
struct CurrentSchemaVersionInTransactionTests {
    @Test
    func currentSchemaVersionInTransaction() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("transaction.sqlite"))
        try await storage.open(schema: MigrationLayouts.baseLayout())
        await #expect(throws: InjectedFailure.self) {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: MigrationLayouts.succeedingLayout(), admission: mintSchemaUpgradeAdmission())
                #expect(try await storage.currentSchemaVersion(for: "MigrateOwner") == 2)
                throw InjectedFailure()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "MigrateOwner") == 1)
        await storage.close()
    }
}
