import PersistenceKit

final class PostgreSQLRedactingTransaction: StorageTransaction, Sendable {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog

    init(inner: any StorageTransaction, forms: PostgresSecretForms) {
        rowStore = PostgreSQLRedactingRowStore(inner: inner.rowStore, forms: forms)
        blobStore = PostgreSQLRedactingBlobStore(inner: inner.blobStore, forms: forms)
        auditLog = PostgreSQLRedactingAuditLog(inner: inner.auditLog, forms: forms)
    }
}
