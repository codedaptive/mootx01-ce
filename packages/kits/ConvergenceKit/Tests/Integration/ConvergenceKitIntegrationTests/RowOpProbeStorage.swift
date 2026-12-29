// RowOpProbeStorage.swift: the recording, refusing storage probe the Federation expunge fence suite runs the engine over.

import Foundation
import PersistenceKit

/// A storage that records the table, operation and transaction context of every
/// row operation, on the storage and inside its transactions, records how each
/// of its transactions ends, and refuses the chosen (table, operation) pairs
/// with `refusalError`. Everything else forwards to `base`.
final class RowOpProbeStorage: Storage, @unchecked Sendable {
    /// One row operation of `RowStore`; the sync-tagged variants are their own
    /// case.
    enum Op: Sendable {
        case insert, upsert, update, delete, query, count, insertSync, upsertSync, deleteSync
    }

    struct Call: Hashable, Sendable {
        let table: String
        let op: Op
    }

    /// Records an operation and its actual transaction context before it is
    /// forwarded or refused.
    struct Observation: Sendable {
        let call: Call
        let transactionID: UUID?
        let isolation: IsolationLevel?
    }

    struct Completion: Sendable {
        let transactionID: UUID
        let rolledBack: Bool
    }

    /// The error every refused operation throws.
    static let refusalError = StorageError.invalidQuery(detail: "table not declared on this storage instance (probe)")

    let base: any Storage
    let refusals: Set<Call>
    let log = Log()

    init(base: any Storage, refusing refusals: Set<Call>) {
        self.base = base; self.refusals = refusals
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore {
        Rows(base: base.rowStore, refusals: refusals, log: log, transactionID: nil, isolation: nil)
    }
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
    func migrate(to schema: SchemaDeclaration) async throws {
        try await base.migrate(to: schema)
    }
    func openExisting(schema: SchemaDeclaration) async throws {
        try await base.openExisting(schema: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        let transactionID = UUID()
        do {
            let result = try await base.transaction(isolation: isolation) { [refusals, log] txn in
                try await block(Transaction(rowStore: Rows(base: txn.rowStore, refusals: refusals,
                                                           log: log, transactionID: transactionID,
                                                           isolation: isolation),
                                            blobStore: txn.blobStore, auditLog: txn.auditLog))
            }
            log.complete(transactionID, rolledBack: false)
            return result
        } catch {
            log.complete(transactionID, rolledBack: true)
            throw error
        }
    }
}
