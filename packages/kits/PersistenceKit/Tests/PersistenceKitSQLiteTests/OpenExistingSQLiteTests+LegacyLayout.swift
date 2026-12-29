import PersistenceKitConformance
import PersistenceKitSQLiteTestSupport

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension OpenExistingSQLiteTests {

    @Test func openExistingRegistersWithoutDDL() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        let before = try openExistingTableList(at: url)
        try await storage.openExisting(schema: openExistingLegacySchema(version: 3))
        let after = try openExistingTableList(at: url)
        #expect(after == before, "openExisting must not create, drop or rename a table")

        let rows = try await storage.rowStore.query(table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["body"] == .text("hello legacy"))
        let projected = try await storage.rowStore.query(
            table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["body"])
        #expect(projected.first?["body"] == .text("hello legacy"))
        await storage.close()
    }

    @Test func ledgerBehindDeclaredVersionIsRefused() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 2)
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        let before = try openExistingTableList(at: url)
        let error = await thrownStorageError { try await storage.openExisting(schema: openExistingLegacySchema(version: 3)) }
        #expect(error == StorageError.frozenSchemaRequiresMigration(kitID: "legacy", storedVersion: 2, declaredVersion: 3))
        #expect(try openExistingTableList(at: url) == before, "a refused openExisting must touch nothing")
        await storage.close()
    }

    @Test func declaredTableMissingIsIncomplete() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        let missing = TableDeclaration(name: "missing", columns: [.text("id")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: openExistingLegacySchema(version: 3, tables: [missing]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: missing"))
        await storage.close()
    }

    @Test func declaredColumnTypeDiffersIsIncomplete() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        let wrongType = TableDeclaration(name: "legacy", columns: [.text("id"), .int("body")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: openExistingLegacySchema(version: 3, tables: [wrongType]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: legacy"))
        await storage.close()
    }

    @Test func crossKitDifferentLayoutIsRefusedWithTheExistingError() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        try await setup.open(schema: SchemaDeclaration(kitID: "other", version: 3, tables: []))
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.openExisting(schema: openExistingLegacySchema(version: 3))
        let other = SchemaDeclaration(kitID: "other", version: 3, tables: [
            TableDeclaration(name: "legacy", columns: [.text("id")], primaryKey: ["id"]),
        ])
        let error = await thrownStorageError { try await storage.openExisting(schema: other) }
        #expect(error == StorageError.constraintViolation(
            detail: "table legacy has conflicting declarations from legacy and other"))
        await storage.close()
    }

}
