// ExpungeFenceProbe.swift: the fence-read announcing, refusing and holding storage of `CloudKitExpungeFenceTests`.
// One type whose Storage and RowStore forwarding runs past 150 lines.

import Foundation
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

/// A storage that announces each committed transaction that read the fence table, once per
/// transaction, refuses the calls in `refusing` with `refusalDetail`, and holds the first call in
/// `holding` until released. Everything else forwards to `base`.
final class ExpungeFenceProbe: Storage, @unchecked Sendable {
    static let refusalDetail = "expunge fence probe refusal"

    let base: any Storage
    let state: ExpungeFenceProbeState

    init(base: any Storage,
         refusing: Set<CloudKitRowOpProbeStorage.Call> = [],
         holding: Set<CloudKitRowOpProbeStorage.Call> = []) {
        self.base = base
        state = ExpungeFenceProbeState(refusing: refusing, holding: holding)
    }

    var log: CloudKitRowOpProbeStorage.Log { state.log }

    /// Whether `error` is this probe's refusal.
    static func isProbeRefusal(_ error: any Error) -> Bool {
        guard case .invalidQuery(let detail)? = error as? StorageError else { return false }
        return detail == refusalDetail
    }

    /// Returns once a call has been held.
    func waitUntilHeld() async {
        for await _ in state.held { break }
    }

    /// Releases the held call.
    func releaseHold() {
        state.release()
    }

    struct Rows: RowStore {
        let base: any RowStore
        let state: ExpungeFenceProbeState
        let transactionReads: CloudKitRowOpProbeStorage.Log?
        let transactionID: UUID?
        let isolation: IsolationLevel?

        private func enter(_ call: CloudKitRowOpProbeStorage.Call, predicate: StoragePredicate? = nil,
                           values: [String: TypedValue] = [:]) async throws {
            try await state.enter(call, transactionID: transactionID, isolation: isolation,
                                  bindings: fencePredicateBindings(predicate) + values.keys.sorted().compactMap { values[$0] })
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .insert), values: values)
            return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .upsert), values: values)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .update), predicate: predicate, values: values)
            return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .delete), predicate: predicate)
            return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            transactionReads?.append(.init(table: table, op: .query))
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            transactionReads?.append(.init(table: table, op: .query))
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            transactionReads?.append(.init(table: table, op: .query))
            try await enter(.init(table: table, op: .query), predicate: predicate)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            transactionReads?.append(.init(table: table, op: .count))
            try await enter(.init(table: table, op: .count), predicate: predicate)
            return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .insertSync), values: values)
            return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await enter(.init(table: table, op: .upsertSync), values: values)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await enter(.init(table: table, op: .deleteSync), predicate: predicate)
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore {
        Rows(base: base.rowStore, state: state, transactionReads: nil, transactionID: nil, isolation: nil)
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
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        let state = self.state
        let reads = CloudKitRowOpProbeStorage.Log()
        let transactionID = UUID()
        let result = try await base.transaction(isolation: isolation) { txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, state: state, transactionReads: reads,
                                                      transactionID: transactionID, isolation: isolation),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
        state.completedFenceTransaction(reads)
        return result
    }
}
