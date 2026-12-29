// AriaV2RecallLowerFailureRefusalTests+FaultingStorage.swift: the storage decorator that fails
// connected recall's walk-only hydration read, for the connected-recall refusal test.

import Foundation
import GeniusLocusKit
import CognitionKit
import CorpusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit
@testable import SynapseKit
@testable import AriaMCP

// MARK: - Faulting storage

/// Fails the first `"drawers"` query that follows the first `"associations"`
/// query, and records that it did. ConnectedRecall reads `"associations"` once,
/// through `kit.recallAssociations`, after anchor recall and before the walk,
/// so the next `"drawers"` read is the walk-only hydration. Copied from
/// CognitionKit's DeclaredReadRefusalTests, whose test target this one does
/// not link.
final class RecallWalkHydrationFault: @unchecked Sendable {
    private let lock = NSLock()
    private var associationsSeen = false
    private var firedCount = 0

    /// The error thrown at the faulted read.
    static let error = StorageError.backendUnavailable(reason: "INJECTED_WALK_HYDRATION_FAULT")

    /// How many reads the fault failed. One when it fired as intended.
    var fired: Int {
        lock.lock()
        defer { lock.unlock() }
        return firedCount
    }

    /// Records a query on `table`; returns the error when this query must fail.
    func tick(table: String) -> StorageError? {
        lock.lock()
        defer { lock.unlock() }
        if table == "associations" {
            associationsSeen = true
            return nil
        }
        guard table == "drawers", associationsSeen, firedCount == 0 else { return nil }
        firedCount += 1
        return Self.error
    }
}

/// A forwarding `RowStore` whose queries go through a `RecallWalkHydrationFault`.
/// Every write forwards unchanged.
private final class RecallWalkHydrationFaultRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let fault: RecallWalkHydrationFault

    init(wrapping inner: any RowStore, fault: RecallWalkHydrationFault) {
        self.inner = inner
        self.fault = fault
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        if let err = fault.tick(table: table) { throw err }
        return try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}

/// A transaction whose row store is the fault decorator over the base
/// transaction's; the blob and audit handles are the base's own.
private struct RecallWalkHydrationFaultTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog

    init(rowStore: any RowStore, base: any StorageTransaction) {
        self.rowStore = rowStore
        self.blobStore = base.blobStore
        self.auditLog = base.auditLog
    }
}

/// A forwarding `Storage` whose row stores, the transaction's included, query
/// through a `RecallWalkHydrationFault`.
final class RecallWalkHydrationFaultingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let fault: RecallWalkHydrationFault

    /// Wrap an opened `inner` backend with `fault`.
    init(wrapping inner: any Storage, fault: RecallWalkHydrationFault) {
        self.inner = inner
        self.fault = fault
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore {
        RecallWalkHydrationFaultRowStore(wrapping: inner.rowStore, fault: fault)
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws {
        try await inner.openExisting(schema: schema)
    }
    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [fault] txn in
            try await block(RecallWalkHydrationFaultTransaction(
                rowStore: RecallWalkHydrationFaultRowStore(wrapping: txn.rowStore, fault: fault),
                base: txn))
        }
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(
        from oldKitID: String, to newKitID: String
    ) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
