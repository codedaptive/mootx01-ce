// TableExistsTests.swift
//
// `Storage.tableExists(_:)` and `Storage.auditTableExists()` on InMemory.
//
// Two cases of the SQLite suite have no InMemory form, and are not repeated here:
// a physical table that no declaration names (InMemory has no raw DDL, so a
// `.custom` operation creates nothing) and a broken connection (the backend has no
// connection to break).
//
// The lookup is an exact key into the backend's table map. Case is significant, and
// the `_storagekit_` refusal is exact: `_STORAGEKIT_meta` is looked up, not refused.
// The audit table is virtual: a non-empty audit append materializes it; open and
// an empty batch do not.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

/// `t(id text pk, n integer)`: the declaration most cases open with.
private let tableT = TableDeclaration(name: "t", columns: [.text("id"), .int("n")], primaryKey: ["id"])

/// A schema for kit `tx`. `tables` defaults to `t`; the rest default to none.
private func txSchema(
    version: Int = 1,
    tables: [TableDeclaration] = [tableT],
    indices: [IndexDeclaration] = [],
    migrations: [Migration] = []
) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "tx", version: version, tables: tables, indices: indices, migrations: migrations)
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

/// A `Storage` that forwards the requirements it implements to `inner`, and
/// implements none of `tableExists(_:)`, `auditTableExists()`,
/// `openExisting(schema:)`, `schemaLedgerVersion(for:)` or `hasNoTables()`, so
/// those take the protocol defaults.
/// OpenExistingBackendTests.swift and SchemaLedgerVersionTests.swift use it too.
final class DefaultsOnlyStorage: Storage, @unchecked Sendable {

    private let inner: any Storage

    init(wrapping inner: any Storage) {
        self.inner = inner
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }

    func schemaLadderBase() -> SchemaLadderBase? { inner.schemaLadderBase() }
    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

struct TableExistsInMemoryTests {

    /// A table the schema declares is found.
    @Test func presentDeclaredTableIsTrue() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        let present = try await storage.tableExists("t")
        #expect(present)
    }

    /// A name nothing creates is not found on a freshly opened store.
    @Test func absentNameIsFalse() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        let absent = try await storage.tableExists("nope")
        #expect(!absent)
    }

    /// A later hop of kit `tx` drops `t` and declares nothing.
    @Test func droppedByAMigrationIsFalse() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        try await storage.runAdmittedLadder(txSchema(version: 2, tables: [], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "t")]),
        ]))
        let dropped = try await storage.tableExists("t")
        #expect(!dropped)
    }

    @Test func newKitNeverDropsAnotherKitsTable() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        try await storage.migrate(to: SchemaDeclaration(kitID: "other", version: 1, tables: [], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "t")]),
        ]))
        try await storage.open(schema: txSchema())
        #expect(try await storage.tableExists("t"))
    }

    /// An index named `ix_t_n` is declared by the schema but is not a table, so the
    /// answer is false. InMemory registers a declared index on its table, never as a
    /// table, so the name is not in its table map.
    @Test func indexNameIsFalse() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema(indices: [
            IndexDeclaration(name: "ix_t_n", table: "t", columns: ["n"]),
        ]))
        let index = try await storage.tableExists("ix_t_n")
        #expect(!index)
    }

    /// The lookup is exact, so `T` does not find `t`.
    @Test func nameIsCaseSensitiveOnInMemory() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        let otherCase = try await storage.tableExists("T")
        #expect(!otherCase)
    }

    /// Each name fails validation before any state is read, and the error carries
    /// the name unchanged.
    @Test func invalidIdentifiersThrowInvalidIdentifier() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        for name in ["a.b", "", "x;--"] {
            let error = await thrownStorageError { _ = try await storage.tableExists(name) }
            #expect(error == StorageError.invalidIdentifier(name: name), "name \(name)")
        }
    }

    /// The exact `_storagekit_` prefix is refused. The same name in another case is
    /// not reserved on InMemory, so it is looked up and not found.
    @Test func reservedPrefixIsExactOnInMemory() async throws {
        let storage = makeInMemoryStorage()
        try await storage.open(schema: txSchema())
        let error = await thrownStorageError { _ = try await storage.tableExists("_storagekit_meta") }
        #expect(error == StorageError.invalidQuery(detail: "reserved table name: _storagekit_meta"))
        let otherCase = try await storage.tableExists("_STORAGEKIT_meta")
        #expect(!otherCase)
    }
}

/// A conformer that implements neither member gets the protocol default,
/// featureGated("tableExists").
struct TableExistsDefaultTests {

    @Test func defaultTableExistsIsFeatureGated() async throws {
        let storage: any Storage = DefaultsOnlyStorage(wrapping: makeInMemoryStorage())
        let error = await thrownStorageError { _ = try await storage.tableExists("t") }
        #expect(error == StorageError.featureGated(feature: "tableExists"))
    }
}

/// One state of a fresh store, and what `auditTableExists()` answers there.
enum AuditTableState: String, CaseIterable, Sendable {
    case fresh, opened, afterAuditAppend, afterEmptyBatch

    /// The contract's answer for this state.
    var expected: Bool { self == .afterAuditAppend }
}

struct AuditTableExistsTests {

    @Test(arguments: AuditTableState.allCases)
    func auditTableExistsOnInMemory(_ state: AuditTableState) async throws {
        let storage: any Storage = makeInMemoryStorage()
        switch state {
        case .fresh: break
        case .opened: try await storage.open(schema: txSchema(tables: []))
        case .afterAuditAppend:
            try await storage.auditLog.append(AuditEvent(
                eventID: UUID(), estateUuid: UUID(), rowId: UUID(),
                hlc: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 1), verb: "capture",
                beforeBitmaps: nil, afterBitmaps: (1, 2, 4),
                beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 0), actor: "test"))
        case .afterEmptyBatch: try await storage.auditLog.appendBatch([])
        }
        #expect(try await storage.auditTableExists() == state.expected)
    }

    @Test func auditTableExistsDefaultIsFeatureGated() async throws {
        let storage: any Storage = DefaultsOnlyStorage(wrapping: makeInMemoryStorage())
        let error = await thrownStorageError { _ = try await storage.auditTableExists() }
        #expect(error == StorageError.featureGated(feature: "auditTableExists"))
    }
}
