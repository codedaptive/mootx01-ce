// codechi:test zit
//! Unit tests: a failed COMMIT closes the bracket.

use super::*;
use std::sync::mpsc;

#[test]
fn a_failed_commit_rolls_back_before_the_bracket_is_released() {
    let dir = crate::test_scratch::ScratchDir::new("failed-commit");
    let path = dir.file("commit.sqlite");
    let storage = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
        ))
        .unwrap(),
    );
    storage
        .inner
        .lock()
        .unwrap()
        .conn
        .execute_batch(
            "PRAGMA foreign_keys = ON;
                 CREATE TABLE parent (id INTEGER PRIMARY KEY);
                 CREATE TABLE child (id INTEGER PRIMARY KEY,
                     parent_id INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);",
        )
        .unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        storage
            .inner
            .lock()
            .unwrap()
            .conn
            .execute_batch("INSERT INTO child (id, parent_id) VALUES (1, 99)")
            .map_err(|e| map_sql_err(e, "child"))
    });
    assert!(result.is_err(), "COMMIT must fail on the deferred foreign key");
    {
        let inner = storage.inner.lock().unwrap();
        assert_eq!(inner.tx_depth, 0);
        assert!(inner.conn.is_autocommit(), "the connection is still inside the failed transaction");
        let children: i64 = inner.conn.query_row("SELECT COUNT(*) FROM child", [], |r| r.get(0)).unwrap();
        assert_eq!(children, 0, "the failed transaction's write must be rolled back");
    }
    // The bracket is released: another thread's transaction opens at once.
    let (done_tx, done_rx) = mpsc::channel();
    {
        let storage = storage.clone();
        std::thread::spawn(move || {
            let _ = storage.transaction(IsolationLevel::Serializable, &mut |_| Ok(()));
            let _ = done_tx.send(());
        });
    }
    assert!(done_rx.recv_timeout(Duration::from_secs(5)).is_ok(), "the bracket was never released");
}

/// A block whose COMMIT fails (a deferred foreign key) rolls its level
/// back and releases the bracket: the call reports the failure, nothing
/// is committed, and another thread's block then opens and commits.
#[test]
fn a_failed_commit_rolls_back_and_releases_the_bracket() {
    let dir = crate::test_scratch::ScratchDir::new("failed-commit");
    let path = dir.file("failed.sqlite");
    let storage = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
        ))
        .unwrap(),
    );
    storage
        .inner
        .lock()
        .unwrap()
        .conn
        .execute_batch(
            "PRAGMA foreign_keys = ON;
                 CREATE TABLE parent (id INTEGER PRIMARY KEY);
                 CREATE TABLE child (id INTEGER PRIMARY KEY,
                     parent_id INTEGER REFERENCES parent(id) DEFERRABLE INITIALLY DEFERRED);",
        )
        .unwrap();
    let failed = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        storage.inner.lock().unwrap().conn
            .execute_batch("INSERT INTO child (id, parent_id) VALUES (1, 99)")
            .map_err(|e| map_sql_err(e, "child"))
    });
    assert!(failed.is_err(), "COMMIT must fail on the deferred foreign key");
    assert_eq!(storage.inner.lock().unwrap().tx_depth, 0, "the failed level must be rolled back");

    // Another thread's block opens and commits: the bracket was released.
    let b = {
        let storage = storage.clone();
        std::thread::spawn(move || {
            storage.transaction(IsolationLevel::Serializable, &mut |_| {
                storage.inner.lock().unwrap().conn
                    .execute_batch("INSERT INTO parent (id) VALUES (7)")
                    .map_err(|e| map_sql_err(e, "parent"))
            })
        })
    };
    b.join().unwrap().unwrap();
    let counts: (i64, i64) = storage.inner.lock().unwrap().conn
        .query_row("SELECT (SELECT COUNT(*) FROM parent), (SELECT COUNT(*) FROM child)", [],
                   |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!(counts, (1, 0), "B's write commits; the failed block's row does not");
}
