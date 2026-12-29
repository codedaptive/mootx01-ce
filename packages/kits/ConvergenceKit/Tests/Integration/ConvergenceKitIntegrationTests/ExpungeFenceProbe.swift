// ExpungeFenceProbe.swift: the recording, refusing storage probe the CloudKit expunge fence suite runs the engine over.

import Foundation
import PersistenceKit

/// A storage that records every row operation with its transaction, isolation and bindings,
/// records each transaction's completion and whether it rolled back, and refuses the calls in
/// `refusing` with `refusalDetail`. Everything else forwards to `base`.
final class ExpungeFenceProbe: Storage, @unchecked Sendable {
    static let refusalDetail = "expunge fence probe refusal"

    let base: any Storage
    let state: ExpungeFenceProbeState

    init(base: any Storage,
         refusing: Set<RowOpCall.Call>) {
        self.base = base
        state = ExpungeFenceProbeState(refusing: refusing)
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore {
        Rows(base: base.rowStore, state: state, transactionID: nil, isolation: nil)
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
        let transactionID = UUID()
        do {
            let result = try await base.transaction(isolation: isolation) { txn in
                try await block(Transaction(rowStore: Rows(base: txn.rowStore, state: state,
                                                          transactionID: transactionID, isolation: isolation),
                                            blobStore: txn.blobStore, auditLog: txn.auditLog))
            }
            state.complete(transactionID, rolledBack: false)
            return result
        } catch {
            state.complete(transactionID, rolledBack: true)
            throw error
        }
    }
}
