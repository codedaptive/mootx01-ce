import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

/// The `StorageTransaction` a `SensitivityFilteredStorage` block receives.
struct SensitivityFilteredTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
}
