// codechi:test zit
//! A commit is visible through a held row-store handle; a rollback leaves no uncommitted row cached.

use persistence_kit::IsolationLevel;
use uuid::Uuid;

use super::support::{Backend, fixture, id_predicate, rolled_back, row, val};

/// R-14: a commit is visible at once through a row-store handle that the
/// caller held before the transaction. The handle warmed "a" first, so a cache
/// that survives the commit would still answer "a".
fn transaction_commit_is_visible_through_held_handle(backend: Backend) {
    let fx = fixture(backend);
    let storage = &fx.storage;
    let id = Uuid::new_v4();
    storage.row_store().insert("items", row(id, "a")).expect("seed row");
    let held = storage.row_store();
    assert_eq!(
        val(held.as_ref(), id).as_deref(),
        Some("a"),
        "{backend:?}: the held handle warms on \"a\""
    );
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().update("items", row(id, "b"), &id_predicate(id)).map(|_| ())
        })
        .expect("transaction commits");
    assert_eq!(
        val(held.as_ref(), id).as_deref(),
        Some("b"),
        "{backend:?}: the commit is visible at once through the held handle"
    );
}

/// R-14: transaction commit is visible through a held handle (SQLite).
#[test]
fn transaction_commit_is_visible_through_held_handle_sqlite() {
    transaction_commit_is_visible_through_held_handle(Backend::Sqlite);
}

/// R-14: transaction commit is visible through a held handle (InMemory).
#[test]
fn transaction_commit_is_visible_through_held_handle_inmemory() {
    transaction_commit_is_visible_through_held_handle(Backend::InMemory);
}

/// R-14: a rollback leaves no uncommitted row in any cache. The reader is a
/// handle made before the transaction and never warmed, so its first read
/// happens inside the block and sees the uncommitted "b". After the rollback
/// that reader must answer "a".
fn rollback_leaves_no_uncommitted_row_in_cache(backend: Backend) {
    let fx = fixture(backend);
    let storage = &fx.storage;
    let id = Uuid::new_v4();
    storage.row_store().insert("items", row(id, "a")).expect("seed row");
    let reader = storage.row_store();
    let mut seen_inside = None;
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().update("items", row(id, "b"), &id_predicate(id))?;
        seen_inside = val(reader.as_ref(), id);
        Err(rolled_back())
    });
    assert!(result.is_err(), "{backend:?}: the block rolls back");
    assert_eq!(
        seen_inside.as_deref(),
        Some("b"),
        "{backend:?}: precondition: the reader sees the uncommitted write inside the block"
    );
    assert_eq!(
        val(reader.as_ref(), id).as_deref(),
        Some("a"),
        "{backend:?}: after the rollback no cache answers the uncommitted \"b\""
    );
}

/// R-14: rollback leaves no uncommitted row in a cache (SQLite).
#[test]
fn rollback_leaves_no_uncommitted_row_in_cache_sqlite() {
    rollback_leaves_no_uncommitted_row_in_cache(Backend::Sqlite);
}

/// R-14: rollback leaves no uncommitted row in a cache (InMemory).
#[test]
fn rollback_leaves_no_uncommitted_row_in_cache_inmemory() {
    rollback_leaves_no_uncommitted_row_in_cache(Backend::InMemory);
}
