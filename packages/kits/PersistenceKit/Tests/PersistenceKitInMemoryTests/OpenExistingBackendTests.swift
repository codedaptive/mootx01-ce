// OpenExistingBackendTests.swift
//
// Read-only registration (`openExisting(schema:)`) on InMemory.
//
// InMemory has no raw DDL, so the legacy table is declared and created by `open`
// at the setup version, not by a `.custom` hop. The cases exercise the rule that
// every declared table must already exist with matching column types.
//
// Not covered here: the cross-kit refusal. SQLite refuses a second kit whose layout
// differs from the registered one. InMemory keeps no owner per table, so there is
// no refusal to mirror; the SQLite case is in its own target.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

/// `legacy(id text, body text)`: the layout the second store registers.
private let legacyTable = TableDeclaration(
    name: "legacy", columns: [.text("id"), .text("body")], primaryKey: ["id"])

/// The declaration for kit `legacy` at `version`.
private func legacySchema(version: Int, tables: [TableDeclaration] = [legacyTable]) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "legacy", version: version, tables: tables)
}

private func makeInMemoryStorage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

/// The `StorageError` that `body` throws. nil when `body` returns, or when it
/// throws some other error, which is recorded as an issue.
private func thrownStorageError(_ body: () async throws -> Void) async -> StorageError? {
    do {
        try await body()
        return nil
    } catch let error as StorageError {
        return error
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return nil
    }
}

struct OpenExistingInMemoryTests {

    /// Open the declaration, then openExisting the same declaration on the same
    /// instance. It succeeds and changes nothing: the ledger version is the same, and
    /// the row reads the same whole-row and projected.
    @Test func openThenOpenExistingOnTheSameInstanceChangesNothing() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: legacySchema(version: 3))
        _ = try await storage.rowStore.insert(
            table: "legacy", values: ["id": .text("row-1"), "body": .text("hello legacy")])
        let versionBefore = try await storage.currentSchemaVersion(for: "legacy")

        try await storage.openExisting(schema: legacySchema(version: 3))

        let versionAfter = try await storage.currentSchemaVersion(for: "legacy")
        #expect(versionAfter == versionBefore)
        let rows = try await storage.rowStore.query(table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["body"] == .text("hello legacy"))
        let projected = try await storage.rowStore.query(
            table: "legacy", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["body"])
        #expect(projected.first?["body"] == .text("hello legacy"))
    }

    /// The stored ledger version is 2 and the declaration says 3. The refusal names
    /// kit `legacy`.
    @Test func ledgerBehindDeclaredVersionIsRefused() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: legacySchema(version: 2))
        let error = await thrownStorageError { try await storage.openExisting(schema: legacySchema(version: 3)) }
        #expect(error == StorageError.frozenSchemaRequiresMigration(kitID: "legacy", storedVersion: 2, declaredVersion: 3))
    }

    /// `missing` is declared but not held by the store.
    @Test func declaredTableMissingIsIncomplete() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: legacySchema(version: 3))
        let missing = TableDeclaration(name: "missing", columns: [.text("id")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: legacySchema(version: 3, tables: [missing]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: missing"))
    }

    /// `body` is text in the store, and the declaration says integer.
    @Test func declaredColumnTypeDiffersIsIncomplete() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: legacySchema(version: 3))
        let wrongType = TableDeclaration(name: "legacy", columns: [.text("id"), .int("body")], primaryKey: ["id"])
        let error = await thrownStorageError {
            try await storage.openExisting(schema: legacySchema(version: 3, tables: [wrongType]))
        }
        #expect(error == StorageError.constraintViolation(detail: "frozen schema is incomplete: legacy"))
    }

    /// The registered table is found, and a later hop of kit `legacy` at version 4
    /// drops it, after which it is not found.
    @Test func legacyTableIsPresentThenDroppedByALaterHop() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: legacySchema(version: 3))
        try await storage.openExisting(schema: legacySchema(version: 3))
        let present = try await storage.tableExists("legacy")
        #expect(present)

        try await storage.runAdmittedLadder(SchemaDeclaration(kitID: "legacy", version: 4, tables: [], migrations: [
            Migration(fromVersion: 3, toVersion: 4, operations: [.dropTable(name: "legacy")]),
        ]))
        let dropped = try await storage.tableExists("legacy")
        #expect(!dropped)
    }
}

/// A conformer that implements neither member gets the protocol default,
/// featureGated("readOnlySchemaRegistration").
struct OpenExistingDefaultTests {

    @Test func defaultOpenExistingIsFeatureGated() async throws {
        let storage: any Storage = DefaultsOnlyStorage(wrapping: makeInMemoryStorage())
        let error = await thrownStorageError { try await storage.openExisting(schema: legacySchema(version: 3)) }
        #expect(error == StorageError.featureGated(feature: "readOnlySchemaRegistration"))
    }
}
