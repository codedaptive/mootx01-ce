// InboundSyncStorage+Storage.swift
//
// The `Storage` surfaces of the inbound seam: the row store and each
// transaction's row store apply the inbound rules; the other handles
// forward to `base` unchanged.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundSyncStorage {

    public var configuration: EstateConfiguration { base.configuration }

    public var rowStore: any RowStore {
        InboundRowStore(base: base.rowStore, auditLog: base.auditLog, scope: .direct(owner: base), now: now)
    }

    public var blobStore: any BlobStore { base.blobStore }
    public var auditLog: any AuditLog { base.auditLog }
    public var observer: any StorageObserver { base.observer }

    public var datasetStore: any DatasetStore {
        get throws { try base.datasetStore }
    }

    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let ledgerPresence: Result<Bool, any Error>
        do {
            ledgerPresence = .success(try await base.tableExists(ErasureLedgerTables.ledger))
        } catch {
            ledgerPresence = .failure(error)
        }
        return try await base.transaction(isolation: isolation) { txn in
            try await block(InboundTransaction(
                rowStore: InboundRowStore(base: txn.rowStore, auditLog: txn.auditLog,
                                          scope: .transaction(ledgerPresence: ledgerPresence), now: now),
                blobStore: txn.blobStore,
                auditLog: txn.auditLog))
        }
    }
}
