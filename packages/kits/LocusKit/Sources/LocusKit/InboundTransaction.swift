import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

/// The `StorageTransaction` an `InboundSyncStorage` block receives.
struct InboundTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
}
