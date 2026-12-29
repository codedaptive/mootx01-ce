// Past 150 lines: the fault-injection test double for the CorpusCountsUpgrade suites' tests; one file keeps the double whole.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusCountsUpgradeTestsFixture {
    // MARK: - Fault injection (test double)

    struct RetiredCountsInjectedFault: Error {}

    /// Fault switches and counters for the owner's storage path. A class, so that the
    /// storage, the transactions and the row stores all see one shared state.
    final class RetiredCountsFaults: @unchecked Sendable {
        enum DeleteFault: Sendable {
            case none
            /// Reports zero affected rows and leaves the row in place.
            case reportZeroWithoutDeleting
            /// Deletes the row, then reports two affected rows.
            case reportTwoAfterDelete
            /// Reports one affected row and leaves the row in place.
            case reportOneWithoutDeleting
        }

        var outsideWrites = 0
        var insideWrites = 0
        var isolations: [IsolationLevel] = []
        var outsideReadFailure: String?
        var insideReadFailure: String?
        var insideDeleteFails = false
        /// Simulates a backend unable to decode one projected counts row.
        var skippedCountsRows = 0
        /// Throws after the body finishes, while the real transaction can still roll back.
        var commitFails = false
        var deleteFault: DeleteFault = .none
        /// After a counts delete inside the transaction, every later counts read in it fails.
        var failCountsReadAfterDelete = false
        var countsDeletedInside = false

        func resetCounters() {
            outsideWrites = 0
            insideWrites = 0
            isolations = []
        }
    }

    /// Counts writes and applies the configured faults. `inside` is true for the row
    /// store a transaction hands to its block, and false for the storage's own row store.
    struct RetiredCountsFaultRows: RowStore {
        let inner: any RowStore
        let faults: RetiredCountsFaults
        let inside: Bool

        private func noteWrite() {
            if inside {
                faults.insideWrites += 1
            } else {
                faults.outsideWrites += 1
            }
        }

        private func failRead(_ table: String) throws {
            if inside {
                if faults.insideReadFailure == table { throw RetiredCountsInjectedFault() }
                if faults.failCountsReadAfterDelete, faults.countsDeletedInside,
                   table == "corpus_provider_counts" {
                    throw RetiredCountsInjectedFault()
                }
            } else if faults.outsideReadFailure == table {
                throw RetiredCountsInjectedFault()
            }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            noteWrite()
            return try await inner.insert(table: table, values: values)
        }

        func upsert(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
            noteWrite()
            return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }

        func update(table: String, values: [String: TypedValue],
                    where predicate: StoragePredicate) async throws -> Int {
            noteWrite()
            return try await inner.update(table: table, values: values, where: predicate)
        }

        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            noteWrite()
            guard inside, table == "corpus_provider_counts" else {
                return try await inner.delete(table: table, where: predicate)
            }
            if faults.insideDeleteFails { throw RetiredCountsInjectedFault() }
            switch faults.deleteFault {
            case .none:
                let removed = try await inner.delete(table: table, where: predicate)
                faults.countsDeletedInside = true
                return removed
            case .reportZeroWithoutDeleting:
                return 0
            case .reportOneWithoutDeleting:
                return 1
            case .reportTwoAfterDelete:
                _ = try await inner.delete(table: table, where: predicate)
                faults.countsDeletedInside = true
                return 2
            }
        }

        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try failRead(table)
            return try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                         limit: limit, offset: offset)
        }

        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try failRead(table)
            return try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                         limit: limit, offset: offset, columns: columns)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try failRead(table)
            return try await inner.count(table: table, where: predicate)
        }

        func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                              orderBy: [OrderClause], limit: Int?, offset: Int?,
                              columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try failRead(table)
            if table == "corpus_provider_counts", faults.skippedCountsRows != 0 {
                return ([], faults.skippedCountsRows)
            }
            return try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                                    limit: limit, offset: offset, columns: columns)
        }
    }

    struct RetiredCountsFaultTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let faults: RetiredCountsFaults

        var rowStore: any RowStore {
            RetiredCountsFaultRows(inner: inner.rowStore, faults: faults, inside: true)
        }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    /// Forwards everything to the real storage. It records the isolation of each
    /// transaction and routes the storage's row store and transactions through the faults.
    final class RetiredCountsFaultStorage: Storage, @unchecked Sendable {
        let inner: any Storage
        let faults: RetiredCountsFaults

        init(inner: any Storage, faults: RetiredCountsFaults) {
            self.inner = inner
            self.faults = faults
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore {
            RetiredCountsFaultRows(inner: inner.rowStore, faults: faults, inside: false)
        }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws {
            try await inner.openExisting(schema: schema)
        }
        func close() async { await inner.close() }

        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            faults.isolations.append(isolation)
            let faults = self.faults
            return try await inner.transaction(isolation: isolation) { tx in
                let result = try await block(RetiredCountsFaultTransaction(inner: tx, faults: faults))
                if faults.commitFails { throw RetiredCountsInjectedFault() }
                return result
            }
        }

        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await inner.currentSchemaVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws
            -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws {
            try await inner.migrate(to: schema)
        }
    }

    static func faultyEstate(_ inner: any Storage)
        -> (storage: RetiredCountsFaultStorage, faults: RetiredCountsFaults) {
        let faults = RetiredCountsFaults()
        return (RetiredCountsFaultStorage(inner: inner, faults: faults), faults)
    }
}
