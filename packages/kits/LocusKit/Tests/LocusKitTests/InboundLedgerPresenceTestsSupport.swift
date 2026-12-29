// InboundLedgerPresenceTestsSupport.swift
// The storage doubles InboundLedgerPresenceTests drives the seam with, nested in the suite:
// a call log, a faulting row store and transaction, and the probing storage.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    /// The calls a `ProbeStorage` saw, in order: `tableExists <name>`, `begin` and
    /// `end` around a transaction, and `deleteSync <table>` on either row store.
    final class ProbeLog: @unchecked Sendable {
        // @unchecked: `entries` is only touched under `lock`.
        private let lock = NSLock()
        private var entries: [String] = []

        var calls: [String] { lock.lock(); defer { lock.unlock() }; return entries }
        func note(_ call: String) { lock.lock(); entries.append(call); lock.unlock() }
    }

    /// A row store over a real one whose `query` of a table named in `failing`
    /// throws that table's error, and whose `deleteSync` is logged.
    struct FaultRowStore: RowStore {
        let base: any RowStore
        let failing: [String: StorageError]
        let log: ProbeLog

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            if let error = failing[table] { throw error }
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            if let error = failing[table] { throw error }
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                                   limit: limit, offset: offset, columns: columns)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            if let error = failing[table] { throw error }
            return try await base.query(table: table, where: predicate, orderBy: orderBy,
                                        limit: limit, offset: offset, columns: columns)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            log.note("deleteSync \(table)")
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    struct FaultTransaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    /// What a `ProbeStorage` answers to `tableExists`.
    enum Probe: Sendable {
        /// The real storage's answer.
        case forward
        /// This error, thrown.
        case fail(StorageError)
    }

    /// A storage over a real in-memory one that logs `tableExists` and the
    /// bounds of each transaction, answers `tableExists` as `probe` says, and
    /// hands out `FaultRowStore`s, on the storage and inside its transactions.
    final class ProbeStorage: Storage, @unchecked Sendable {
        // @unchecked: every stored property is immutable; `log` locks itself.
        let base: any Storage
        let failing: [String: StorageError]
        let probe: Probe
        let log = ProbeLog()

        init(schema: SchemaDeclaration, failing: [String: StorageError] = [:], probe: Probe = .forward) async throws {
            base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            self.failing = failing
            self.probe = probe
            try await base.open(schema: schema)
        }

        var configuration: EstateConfiguration { base.configuration }
        var rowStore: any RowStore { FaultRowStore(base: base.rowStore, failing: failing, log: log) }
        var blobStore: any BlobStore { base.blobStore }
        var auditLog: any AuditLog { base.auditLog }
        var observer: any StorageObserver { base.observer }
        var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
        func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
        func close() async { await base.close() }
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await base.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await base.currentSchemaVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await base.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
        func tableExists(_ name: String) async throws -> Bool {
            log.note("tableExists \(name)")
            switch probe {
            case .forward: return try await base.tableExists(name)
            case .fail(let error): throw error
            }
        }
        func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            log.note("begin")
            let result = try await base.transaction(isolation: isolation) { [failing, log] txn in
                try await block(FaultTransaction(rowStore: FaultRowStore(base: txn.rowStore, failing: failing, log: log),
                                                 blobStore: txn.blobStore, auditLog: txn.auditLog))
            }
            log.note("end")
            return result
        }
        func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
        func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    }
}
