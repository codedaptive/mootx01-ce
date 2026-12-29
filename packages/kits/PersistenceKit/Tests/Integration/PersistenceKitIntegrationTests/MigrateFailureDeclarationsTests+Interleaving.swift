@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {


    @Test func sqliteOpenExistingSurvivesOtherTransactionRollback() async throws {
        let url = PersistenceScratchDirectory.url("open-existing-rollback.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())

        try await storage.open(schema: Self.emptyProbe)
        let (migrated, migratedSignal) = AsyncStream<Void>.makeStream()
        let (openedOther, openedOtherSignal) = AsyncStream<Void>.makeStream()
        let other = Task {
            defer { openedOtherSignal.finish() }
            for await _ in migrated { break }
            try await storage.openExisting(schema: MigrationLayouts.reopenedLayout())
        }
        await #expect(throws: Rollback.self) {
            try await storage.transaction { _ in
                defer { migratedSignal.finish() }
                try await migrateSchema(of: storage, to: MigrationLayouts.succeedingLayout(), admission: mintSchemaUpgradeAdmission())
                migratedSignal.yield(())
                for await _ in openedOther { break }
                throw Rollback()
            }
        }
        try await other.value
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1,
                "the ledger row must roll back with the transaction")

        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.reopenedRecords]))
        } catch {
            Issue.record("the layout B registered must survive A's rollback, so a kit declaring it must be accepted; got \(error)")
        }
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.baseRecords]))
            Issue.record("the base layout must be refused: the registry must not hold it after A's rollback")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from MigrateOwner and MigrateProbe"),
                    "the refusal must name MigrateOwner as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the base-layout probe, got \(error)")
        }
        await storage.close()
    }
}
