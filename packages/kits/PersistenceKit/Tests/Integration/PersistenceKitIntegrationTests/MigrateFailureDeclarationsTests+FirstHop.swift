@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {
    @Test func sqliteFailedFirstHopOutsideTransactionDropsNewTable() async throws {
        let url = PersistenceScratchDirectory.url("failed-first-hop.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        _ = try await seedRecord(storage)
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.firstHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("a first hop whose second operation fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the failed first hop, got \(error)")
        }
        try await expectFirstHopFailureKeptDeclarations(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the failed first hop must leave no new table (have \(tablesAfter))")
        #expect(columnsAfter == columnsBefore, "the failed first hop must leave records' columns alone")
    }

    @Test func sqliteFailedFirstHopCaughtThenCommittedDropsNewTable() async throws {
        let url = PersistenceScratchDirectory.url("failed-first-hop-committed.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        _ = try await seedRecord(storage)
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        try await storage.transaction { _ in
            do {
                try await migrateSchema(of: storage, to: MigrationLayouts.firstHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a first hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the failed first hop, got \(error)")
            }
        }
        try await expectFirstHopFailureKeptDeclarations(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the committed transaction must leave no new table (have \(tablesAfter))")
        #expect(columnsAfter == columnsBefore, "the committed transaction must leave records' columns alone")
    }
}
