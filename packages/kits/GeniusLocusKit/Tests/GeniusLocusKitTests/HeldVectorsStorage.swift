// HeldVectorsStorage.swift
//
// A storage decorator that holds a vector store inside its `vectors` deletes or just
// after a `vectors` write commits; FactVectorLifecycleTests closes the estate meanwhile.

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

/// Where a `HeldVectorsStorage` holds: inside each `vectors` delete (the
/// retired-fact sweep's, which runs outside any transaction), or just after a
/// transaction that inserted or upserted `vectors` rows commits (the span rows
/// `writeSpanVectors` writes in one block). The second hold sits after the
/// commit, not inside the block: the test's reopen is a write and would
/// otherwise wait for the held block (PERSISTENCEKIT_SPEC B-2a).
enum HeldVectorsCall: Sendable { case delete, afterWrite }

/// Records that a `vectors` insert or upsert ran, so the storage can hold
/// after the transaction that made it commits.
actor VectorsWriteSeen {
    private var seen = false
    func mark() { seen = true }
    func take() -> Bool { defer { seen = false }; return seen }
}

/// A row store that holds every `vectors` delete at `hold` (`.delete`), or
/// marks `seen` on every `vectors` insert and upsert (`.afterWrite`); every
/// other call forwards at once. A test holds the duty's retired-fact sweep
/// inside its delete, or a fact's batch just after its row write commits, this
/// way and closes the estate meanwhile. Swift only: the Rust batch runs under
/// the coordinator borrow, which a close cannot interleave.
private struct HeldVectorsRowStore: RowStore {
    let inner: any RowStore
    let holding: HeldVectorsCall
    let hold: @Sendable () async -> Void
    let seen: VectorsWriteSeen

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        if table == "vectors", holding == .afterWrite { await seen.mark() }
        return try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        if table == "vectors", holding == .afterWrite { await seen.mark() }
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        if table == "vectors", holding == .delete { await hold() }
        return try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                              offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// The estate's storage, except that its row store is a
/// `HeldVectorsRowStore`. A vector store over it holds at `hold` where
/// `holding` says.
final class HeldVectorsStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let holding: HeldVectorsCall
    let hold: @Sendable () async -> Void
    let seen = VectorsWriteSeen()

    init(inner: any Storage, holding: HeldVectorsCall, hold: @escaping @Sendable () async -> Void) {
        self.inner = inner
        self.holding = holding
        self.hold = hold
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore {
        HeldVectorsRowStore(inner: inner.rowStore, holding: holding, hold: hold, seen: seen)
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        // The block's row store is the same decorator over the transaction's
        // own: the vector store's span writes run inside blocks
        // (PERSISTENCEKIT_SPEC B-2a).
        let result = try await inner.transaction(isolation: isolation) { [holding, hold, seen] txn in
            try await block(DecoratedTransaction(
                rowStore: HeldVectorsRowStore(inner: txn.rowStore, holding: holding, hold: hold, seen: seen),
                base: txn))
        }
        if holding == .afterWrite, await seen.take() { await hold() }
        return result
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
