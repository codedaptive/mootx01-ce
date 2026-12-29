import PersistenceKit

/// The `StorageTransaction` a `CorpusInboundSyncStorage` block receives.
struct CorpusInboundTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
}
