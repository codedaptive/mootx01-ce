// codechi:test zit
//! The owner thread writes and nests inside its own bracket, and a panic or rollback releases it cleanly.

use super::*;

// ─── The owner still writes inside its own bracket ──────────────────────────

/// The owner thread reaches the storage through the transaction handle and
/// through the shared storage's own `row_store()`. Both join the bracket (they
/// roll back with it) and neither waits on the gate, which would deadlock.
#[test]
fn owner_writes_join_without_deadlock() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let ids = [Uuid::new_v4(), Uuid::new_v4()];
        let shared = fx.storage.clone();
        let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", row(ids[0], "txn"))?;
            shared.row_store().insert("items", row(ids[1], "shared"))?;
            Err(injected())
        });
        assert!(result.is_err());
        for id in ids {
            assert_eq!(val(&fx.storage, id), None, "{backend:?}: an owner write must roll back with its bracket");
        }
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |_| {
                shared.row_store().insert("items", row(ids[0], "shared-commit")).map(|_| ())
            })
            .unwrap();
        assert_eq!(val(&fx.storage, ids[0]).as_deref(), Some("shared-commit"));
    }
}

// ─── Nested owner transactions keep today's semantics ───────────────────────

/// A transaction opened by the owner inside its own body runs nested (SQLite:
/// a SAVEPOINT; InMemory: a nested snapshot).
#[test]
fn nested_owner_transaction_runs() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (outer, inner) = (Uuid::new_v4(), Uuid::new_v4());
        let shared = fx.storage.clone();
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().insert("items", row(outer, "outer"))?;
                shared.transaction(IsolationLevel::Serializable, &mut |nested| {
                    nested.row_store().insert("items", row(inner, "inner")).map(|_| ())
                })
            })
            .unwrap();
        assert_eq!(val(&fx.storage, outer).as_deref(), Some("outer"), "{backend:?}");
        assert_eq!(val(&fx.storage, inner).as_deref(), Some("inner"), "{backend:?}");
    }
}

// ─── A panic inside a bracket releases it ───────────────────────────────────

/// A panic in a transaction block unwinds through `transaction()`. The bracket
/// must roll back and release ownership on the way out; otherwise every other
/// thread's write would wait forever for a bracket nobody can close.
#[test]
fn panic_inside_transaction_releases_the_bracket() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let (a_id, b_id) = (Uuid::new_v4(), Uuid::new_v4());
        let a = {
            let storage = fx.storage.clone();
            thread::spawn(move || {
                let _ = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                    txn.row_store().insert("items", row(a_id, "a"))?;
                    panic!("injected panic inside the bracket");
                });
            })
        };
        assert!(a.join().is_err(), "{backend:?}: the block must have panicked");
        let (done_tx, done_rx) = mpsc::channel();
        {
            let storage = fx.storage.clone();
            thread::spawn(move || {
                storage.row_store().insert("items", row(b_id, "b")).unwrap();
                let _ = done_tx.send(());
            });
        }
        assert!(done_rx.recv_timeout(Duration::from_secs(10)).is_ok(),
            "{backend:?}: a write after the panicked bracket never ran: the bracket was not released");
        assert_eq!(val(&fx.storage, a_id), None, "{backend:?}: the panicked bracket must roll back");
        assert_eq!(val(&fx.storage, b_id).as_deref(), Some("b"));
    }
}

/// A panic restores the InMemory snapshot and counts as a rollback, the same
/// as an error does.
#[test]
fn inmemory_panic_counts_as_a_rollback() {
    use persistence_kit::StorageIntrospection;
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&schema()).unwrap();
    let before = storage.stats(0).unwrap().transaction_rollback_count.unwrap_or(0);
    let panicked = {
        let storage = storage.clone();
        thread::spawn(move || {
            let _ = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.row_store().insert("items", row(Uuid::new_v4(), "a"))?;
                panic!("injected panic inside the bracket");
            });
        })
        .join()
    };
    assert!(panicked.is_err());
    let after = storage.stats(0).unwrap().transaction_rollback_count.unwrap_or(0);
    assert_eq!(after, before + 1, "a panicked transaction must count as one rollback");
}

// ─── InMemory: a nested commit keeps the outer notification buffer ──────────

/// A nested owner transaction must neither drop nor flush the outer
/// transaction's buffered notifications: observers learn of the outer writes
/// only if the outer transaction commits.
#[test]
fn inmemory_outer_rollback_after_nested_commit_notifies_nothing() {
    let fx = fixture(Backend::InMemory);
    let rx = fx.storage.observer()
        .observe("items", std::collections::BTreeSet::from([persistence_kit::StorageEvent::Insert]))
        .unwrap();
    let ids = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let shared = fx.storage.clone();
    let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert("items", row(ids[0], "outer-1"))?;
        shared.transaction(IsolationLevel::Serializable, &mut |nested| {
            nested.row_store().insert("items", row(ids[1], "nested")).map(|_| ())
        })?;
        txn.row_store().insert("items", row(ids[2], "outer-2"))?;
        Err(injected())
    });
    assert!(result.is_err());
    fx.storage.row_store().insert("items", row(ids[3], "marker")).unwrap();
    let first = rx.recv_timeout(Duration::from_secs(10)).expect("the marker notification");
    assert_eq!(first.values.as_ref().and_then(|v| v.get("val")), Some(&TypedValue::Text("marker".into())),
        "observers saw a rolled-back write first: {:?}", first.values);
}
