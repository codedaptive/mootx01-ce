import PersistenceKit

struct LateWriteTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let tables: LateWriteTables
    var rowStore: any RowStore { LateWriteRows(inner: inner.rowStore, tables: tables) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
}
