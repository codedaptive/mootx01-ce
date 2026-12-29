@testable import PersistenceKitSchemaMigrationsTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {
    static let emptyProbe = SchemaDeclaration(kitID: "MigrateProbe", version: 1, tables: [])

    func expectRegistryHoldsBaseLayout(_ storage: SQLiteStorage) async {
        do {
            try await storage.open(schema: Self.emptyProbe)
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.baseRecords]))
        } catch {
            Issue.record("the registry must hold the base records layout, so a kit declaring it must be accepted; got \(error)")
        }
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.changedRecords]))
            Issue.record("the registry must not hold the changed records layout, so a kit declaring it must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.kitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.kitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the changed-layout probe, got \(error)")
        }
    }

    func expectCommittedRegistry(_ storage: SQLiteStorage) async {
        do {
            try await storage.open(schema: Self.emptyProbe)
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.changedRecords]))
        } catch {
            Issue.record("the registry must hold the records layout the committed hop wrote, so a kit declaring it must be accepted; got \(error)")
        }
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.baseRecords]))
            Issue.record("the registry must not hold the base records layout once the committed hop wrote ref_id, so a kit declaring it must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.kitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.kitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the base-layout probe, got \(error)")
        }
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.otherLinked]))
            Issue.record("the registry must hold linked, so a kit declaring a different linked layout must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.kitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.kitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the linked probe, got \(error)")
        }
    }

    func expectSideTableRefused(_ storage: SQLiteStorage) async {
        await #expect(throws: (any Error).self,
                      "side_table must not exist after the failed first hop, so an insert into it must throw") {
            _ = try await storage.rowStore.insert(table: "side_table", values: [
                "id": .uuid(UUID()), "note": .text("n"),
            ])
        }
    }
}
