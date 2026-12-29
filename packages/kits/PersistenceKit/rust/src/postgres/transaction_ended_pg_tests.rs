// codechi:test zit
//! PERSISTENCEKIT_SPEC B-2c on PostgreSQL: a failed statement ends the transaction block, without a server.

use super::*;

fn context() -> (Arc<Pool>, PgTransactionContext) {
    let pool = Arc::new(Pool::new(
        "postgres://nobody@127.0.0.1:1/nonexistent".into(),
        ESTATE_SCHEMA_NAME.into(),
        1,
        0.05,
        30.0,
    ));
    // client: None, so Drop never touches the pool pointer.
    let pc = PooledClient { client: None, pool: Arc::as_ptr(&pool) };
    let ctx = PgTransactionContext {
        conn: TxConn { client: Arc::new(Mutex::new(pc)), state: Arc::new(TxState::default()) },
        schema: Arc::new(Mutex::new(SharedSchema { schema: None })),
        observers: Arc::new(ObserverRegistry::default()),
        encryption_config: EstateEncryptionConfig::plaintext(),
        skip_summary_sink: Arc::new(Mutex::new(None)),
        forms: pool.secret_forms.clone(),
    };
    (pool, ctx)
}

fn item() -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("val".to_string(), TypedValue::Text("a".into()))])
}

fn is_ended<T: std::fmt::Debug>(r: &StorageResult<T>) -> bool {
    matches!(r, Err(StorageError::TransactionEnded { .. }))
}

#[test]
fn caught_statement_failure_refuses_later_operations_and_the_commit() {
    let (_pool, ctx) = context();
    let state = ctx.conn.state.clone();
    let outcome = run_block_then_gate(&ctx, &mut |tx| {
        let rows = tx.row_store();
        state.inject_statement_failure.store(true, AtomicOrdering::SeqCst);
        // The block catches the statement's error and carries on.
        let first = rows.insert("items", item());
        assert!(matches!(first, Err(StorageError::BackendError { .. })), "{first:?}");
        assert!(state.ended.load(AtomicOrdering::SeqCst));
        // Every later operation is refused before it reaches the
        // connection: reads, writes, and the other two stores.
        assert!(is_ended(&rows.insert("items", item())));
        assert!(is_ended(&rows.count("items", None)));
        assert!(is_ended(&tx.blob_store().put("k", b"v")));
        assert!(is_ended(&tx.audit_log().count()));
        Ok(())
    });
    assert!(is_ended(&outcome), "{outcome:?}");
}

#[test]
fn statement_failure_keeps_the_first_error_text() {
    let state = TxState::default();
    let first =
        state.statement_failed(StorageError::BackendError { underlying: "first".into() });
    assert!(matches!(first, StorageError::BackendError { .. }));
    state.statement_failed(StorageError::BackendError { underlying: "second".into() });
    match state.ensure_open("COMMIT") {
        Err(StorageError::TransactionEnded { detail }) => {
            assert!(detail.starts_with("COMMIT refused"), "{detail}");
            assert!(detail.contains("first") && !detail.contains("second"), "{detail}");
        }
        other => panic!("expected TransactionEnded, got {other:?}"),
    }
}

#[test]
fn error_that_is_not_a_statement_failure_does_not_mark() {
    // A rejected identifier fails before any statement: the server
    // transaction is intact and the block may carry on and commit.
    let (_pool, ctx) = context();
    let outcome = run_block_then_gate(&ctx, &mut |tx| {
        let r = tx.row_store().insert("bad table", item());
        assert!(r.is_err() && !is_ended(&r), "{r:?}");
        Ok(())
    });
    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(!ctx.conn.state.ended.load(AtomicOrdering::SeqCst));
}

/// The transaction-scoped count validates the table name before any SQL
/// is built or the connection is locked (the client is None here, so
/// reaching it would panic), and a rejected name does not mark.
#[test]
fn count_rejects_an_unsafe_table_name_before_any_statement() {
    let (_pool, ctx) = context();
    let r = ctx.row_store().count("items\" ; DROP TABLE x; --", None);
    assert!(matches!(r, Err(StorageError::InvalidIdentifier { .. })), "{r:?}");
    assert!(!ctx.conn.state.ended.load(AtomicOrdering::SeqCst));
}

#[test]
fn block_error_propagates_unchanged() {
    let (_pool, ctx) = context();
    let outcome = run_block_then_gate(&ctx, &mut |_| {
        Err(StorageError::InvalidQuery { detail: "block".into() })
    });
    assert!(matches!(outcome, Err(StorageError::InvalidQuery { .. })), "{outcome:?}");
}
