//! `PgTransactionContext`: the transaction's stores, all on the bracket connection.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Transaction context — routes all sub-store calls through one connection.
//
// PgTransactionContext wraps the single PooledClient checked out for the
// transaction bracket. Every sub-store (TxRowStore, TxBlobStore,
// TxAuditLog) holds Arc<Mutex<PooledClient>> and locks it
// per operation to execute SQL on that connection. BEGIN was issued before
// this context is constructed; COMMIT or ROLLBACK follows after block()
// returns. All DML therefore participates in the same PG transaction.
//
// A single connection is held for the bracket and every sub-store call is
// routed through it.
// ─────────────────────────────────────────────────────────────────────

pub(super) struct PgTransactionContext {
    pub(super) conn: TxConn,
    pub(super) schema: Arc<Mutex<SharedSchema>>,
    pub(super) observers: Arc<ObserverRegistry>,
    pub(super) encryption_config: EstateEncryptionConfig,
    pub(super) skip_summary_sink: SharedSkipSummarySink,
    pub(super) forms: Arc<PostgresSecretForms>,
}

impl StorageTransaction for PgTransactionContext {
    /// The transaction's own uncached row store (PERSISTENCEKIT_SPEC B-2a).
    /// Reads never admit uncommitted rows to the storage's shared cache; the
    /// storage evicts every present entry when the transaction ends.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RedactingRowStore {
            inner: Arc::new(TxRowStore {
                conn: self.conn.clone(),
                schema: self.schema.clone(),
                encryption_config: self.encryption_config.clone(),
                skip_summary_sink: self.skip_summary_sink.clone(),
            }),
            forms: self.forms.clone(),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        Arc::new(RedactingBlobStore { inner: Arc::new(TxBlobStore { conn: self.conn.clone() }), forms: self.forms.clone() })
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RedactingAuditLog { inner: Arc::new(TxAuditLog { conn: self.conn.clone() }), forms: self.forms.clone() })
    }
}
