// InMemoryTransaction.swift

import Foundation
import PersistenceKit
import SubstrateTypes

final class InMemoryTransaction: StorageTransaction, Sendable {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog

    init(stateActor: InMemoryStateActor) {
        self.rowStore = InMemoryRowStore(stateActor: stateActor)
        self.blobStore = InMemoryBlobStore(stateActor: stateActor)
        self.auditLog = InMemoryAuditLog(stateActor: stateActor)
    }
}
