import PersistenceKit

struct MigrationRecordingTransaction: StorageTransaction {
    let base: any StorageTransaction
    let recorder: MigrationRecordingStorage
    var rowStore: any RowStore { MigrationRecordingRows(base: base.rowStore, recorder: recorder) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
}
