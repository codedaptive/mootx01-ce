// RowOpProbeStorage: a storage that logs, gates and refuses chosen row operations.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

/// A storage that records the table and operation of every row operation, on
/// the storage and inside its transactions, and refuses the chosen
/// (table, operation) pairs with the `Refusal` it is given (`invalidQuery`
/// unless a test picks `constraintViolation`). `open(schema:)` fails when
/// `refuseOpen` is set. `currentSchemaVersion(for:)` throws for one kit
/// once a test calls `failSchemaVersionRead`. A `Gate` holds one chosen
/// operation until the test opens it. `currentSchemaVersion(for:)` and
/// `openExisting(schema:)` are logged, gated and refused like a row
/// operation, under `Op.schemaVersion` and `Op.openExisting` with the kit ID
/// in `Call.table`. Everything else forwards to `base`.
final class RowOpProbeStorage: Storage, @unchecked Sendable {
    /// The detail every refusal carries, so a test can tell the probe's
    /// refusal from any other storage error of the same case.
    static let refusalDetail = "table not declared on this storage instance (probe)"

    let base: any Storage
    let refusals: Set<Call>
    let refusal: Refusal
    let refuseOpen: StorageError?
    let gate: Gate?
    let log = Log()

    init(base: any Storage, refusing refusals: Set<Call> = [], answering refusal: Refusal = .invalidQuery,
         refuseOpen: Bool = false, gate: Gate? = nil) {
        self.base = base; self.refusals = refusals; self.refusal = refusal
        self.refuseOpen = refuseOpen ? .backendError(underlying: "open refused by the probe") : nil
        self.gate = gate
    }

    static func isProbeRefusal(_ error: any Error) -> Bool {
        switch error as? StorageError {
        case .invalidQuery(let detail)?, .constraintViolation(let detail)?, .featureGated(let detail)?:
            return detail == refusalDetail
        default: return false
        }
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore {
        Rows(base: base.rowStore, refusals: refusals, refusal: refusal, gate: gate, log: log,
             transactionID: nil, isolation: nil)
    }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws {
        if let refuseOpen { throw refuseOpen }
        try await base.open(schema: schema)
    }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    /// The kit whose ledger-version read fails, and the error it fails with.
    /// Armed by the test after setup, so `enable` and earlier pulls read the
    /// real version.
    private let versionFaultLock = NSLock()
    private var versionFault: (kitID: String, error: StorageError)?

    /// From now on `currentSchemaVersion(for: kitID)` throws `error`.
    func failSchemaVersionRead(for kitID: String, with error: StorageError) {
        versionFaultLock.lock(); versionFault = (kitID, error); versionFaultLock.unlock()
    }

    private func armedVersionFault(for kitID: String) -> StorageError? {
        versionFaultLock.lock(); defer { versionFaultLock.unlock() }
        return versionFault?.kitID == kitID ? versionFault?.error : nil
    }

    /// Logs, gates and refuses a kit-schema call as `Rows.check` does a row operation.
    private func checkSchemaCall(_ kitID: String, _ op: Op) async throws {
        let call = Call(table: kitID, op: op)
        log.append(call)
        await gate?.pass(call)
        if refusals.contains(call) { throw refusal.error }
    }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await checkSchemaCall(kitID, .schemaVersion)
        if let fault = armedVersionFault(for: kitID) { throw fault }
        return try await base.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        try await base.migrate(to: schema)
    }
    func openExisting(schema: SchemaDeclaration) async throws {
        try await checkSchemaCall(schema.kitID, .openExisting)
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
            let result = try await base.transaction(isolation: isolation) { [refusals, refusal, gate, log] txn in
                try await block(Transaction(rowStore: Rows(base: txn.rowStore, refusals: refusals, refusal: refusal,
                                                           gate: gate, log: log, transactionID: transactionID,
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
