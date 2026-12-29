@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite("Migrate failure leaves declarations (SQLite)", .persistenceScratchDirectory, .timeLimit(.minutes(1)))
struct MigrateFailureDeclarationsSQLiteTests {


    @Test func sqliteLadderHoleOutsideTransactionLeavesDeclarations() async throws {
        let url = PersistenceScratchDirectory.url("migrate-hole.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.holeLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("a migrate with no hop from the stored version must be refused")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 1, "the refusal must name the stored version 1")
        } catch {
            Issue.record("expected the ladder-hole refusal, got \(error)")
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1)
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the refused migrate must create no table")
        #expect(columnsAfter == columnsBefore, "the refused migrate must leave records' columns alone")
    }

    @Test func sqliteFailedHopOutsideTransactionLeavesDeclarations() async throws {
        let url = PersistenceScratchDirectory.url("migrate-failed-hop.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.failingLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("a hop whose second statement fails must throw")
        } catch StorageError.migrationFailed {
        } catch {
            Issue.record("expected migrationFailed from the failed hop, got \(error)")
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1)
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the failed hop must create no table")
        #expect(columnsAfter == columnsBefore, "the failed hop must leave no column behind")
    }


    @Test func sqliteLadderHoleCaughtThenCommittedLeavesDeclarations() async throws {
        let url = PersistenceScratchDirectory.url("migrate-hole-committed.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        try await storage.transaction { _ in
            do {
                try await migrateSchema(of: storage, to: MigrationLayouts.holeLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a migrate with no hop from the stored version must be refused")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 1, "the refusal must name the stored version 1")
            } catch {
                Issue.record("expected the ladder-hole refusal, got \(error)")
            }
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1)
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the committed transaction must create no table")
        #expect(columnsAfter == columnsBefore, "the committed transaction must leave records' columns alone")
    }

    @Test func sqliteFailedHopCaughtThenCommittedLeavesDeclarations() async throws {
        let url = PersistenceScratchDirectory.url("migrate-failed-hop-committed.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let tablesBefore = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsBefore = try rawNames(at: url, MigrationLayouts.recordsColumns)

        try await storage.transaction { _ in
            do {
                try await migrateSchema(of: storage, to: MigrationLayouts.failingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a hop whose second statement fails must throw")
            } catch StorageError.migrationFailed {
            } catch {
                Issue.record("expected migrationFailed from the failed hop, got \(error)")
            }
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1)
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()

        let tablesAfter = try rawNames(at: url, MigrationLayouts.tableList)
        let columnsAfter = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(tablesAfter == tablesBefore, "the committed transaction must create no table")
        #expect(columnsAfter == columnsBefore, "the committed transaction must leave no column behind")
    }
}
