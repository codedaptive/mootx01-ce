import PersistenceKit

struct DerivedTransaction: StorageTransaction {
    let base: any StorageTransaction
    let owner: DerivationSyncStorage
    var rowStore: any RowStore { DerivedRowStore(base: base.rowStore, owner: owner) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
}
