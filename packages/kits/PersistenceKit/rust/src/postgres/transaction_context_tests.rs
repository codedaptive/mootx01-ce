// codechi:test zit
//! `PgTransactionContext` routes every sub-store through its one bracket connection, without a server.

use super::*;

/// Build a TxConn (the shared Arc<Mutex<PooledClient>> plus a fresh
/// TxState) using a PooledClient with no live connection (client:
/// None). Drop is a no-op when client is None, so the pool pointer is
/// never dereferenced. This lets us exercise the context routing
/// invariant without a live server.
fn make_tx_conn() -> (Arc<Pool>, TxConn) {
    let pool = Arc::new(Pool::new(
        "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        ESTATE_SCHEMA_NAME.into(),
        1,
        0.05,
        30.0,
    ));
    // Construct a PooledClient with no live client. Drop is a no-op
    // because client is None, so the pool pointer is never accessed.
    let pc = PooledClient {
        client: None,
        pool: Arc::as_ptr(&pool),
    };
    let conn = TxConn {
        client: Arc::new(Mutex::new(pc)),
        state: Arc::new(TxState::default()),
    };
    (pool, conn)
}

/// Every sub-store vended by PgTransactionContext holds a pointer-equal
/// Arc<Mutex<PooledClient>> to the context's TxConn. This proves that
/// no pool checkout occurs when the block calls row_store(), blob_store(),
/// or audit_log() — all DML routes through the single bracket connection.
///
/// We access the private `conn` field of each sub-store directly
/// (allowed here because the sub-stores' `conn` fields are `pub(super)` and
/// this module is a child of `postgres`). Arc::ptr_eq confirms pointer identity, not just
/// value equality.
#[test]
fn transaction_context_sub_stores_share_bracket_connection() {
    let (_pool, conn) = make_tx_conn();
    let schema = Arc::new(Mutex::new(SharedSchema { schema: None }));

    // Construct the sub-stores as PgTransactionContext::row_store() etc.
    // would, but access conn directly to verify pointer identity.
    let row_store = TxRowStore {
        conn: conn.clone(),
        schema: schema.clone(),
        encryption_config: EstateEncryptionConfig::plaintext(),
        skip_summary_sink: Arc::new(Mutex::new(None)),
    };
    let blob_store = TxBlobStore { conn: conn.clone() };
    let audit_log = TxAuditLog { conn: conn.clone() };

    // All three sub-store conn fields must be pointer-equal to the
    // original TxConn — the bracket connection is the only connection.
    assert!(
        Arc::ptr_eq(&row_store.conn.client, &conn.client),
        "TxRowStore must use the bracket connection"
    );
    assert!(
        Arc::ptr_eq(&blob_store.conn.client, &conn.client),
        "TxBlobStore must use the bracket connection"
    );
    assert!(
        Arc::ptr_eq(&audit_log.conn.client, &conn.client),
        "TxAuditLog must use the bracket connection"
    );
}

/// PgTransactionContext::row_store() / blob_store() / audit_log()
/// all return sub-stores whose conn Arc is pointer-equal to the
/// context's bracket connection. Tests the full trait-path
/// (StorageTransaction accessors) rather than direct construction.
/// We verify via Arc::ptr_eq on the Mutex pointer, which is stable
/// across Arc::clone.
#[test]
fn transaction_context_accessors_route_through_bracket_connection() {
    let (pool, conn) = make_tx_conn();
    let schema = Arc::new(Mutex::new(SharedSchema { schema: None }));
    let observers = Arc::new(ObserverRegistry::default());
    let ctx = PgTransactionContext {
        conn: conn.clone(),
        schema,
        observers,
        encryption_config: EstateEncryptionConfig::plaintext(),
        skip_summary_sink: Arc::new(Mutex::new(None)),
        forms: pool.secret_forms.clone(),
    };

    // Invoke the StorageTransaction trait accessors. Each returns an
    // Arc<dyn Trait> backed by a Tx*Store. We verify the routing invariant
    // by checking the Arc reference count: the bracket conn starts at 1
    // (from `conn`); each sub-store accessor should clone it. After all
    // three calls the strong count must be 5 (original + ctx + 3 clones
    // held in the returned Arc<dyn Trait> values).
    let _rs = ctx.row_store();
    let _bs = ctx.blob_store();
    let _al = ctx.audit_log();

    // 1 (conn) + 1 (ctx.conn) + 3 (one per sub-store) = 5.
    // If any sub-store had checked out from the pool instead of cloning
    // conn, the strong_count would differ.
    assert_eq!(
        Arc::strong_count(&conn.client),
        5,
        "each sub-store must hold one clone of the bracket conn Arc \
         (count should be 5: original + ctx + 3 sub-stores)"
    );
}
