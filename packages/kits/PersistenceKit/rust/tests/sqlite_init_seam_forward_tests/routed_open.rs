// codechi:test rit
//! Vectors 1-3: the seam refuses, repeats and stands aside on a routed `sqlite_open_v2`.

use crate::common::ScratchDir;
use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
use persistence_kit::sqlite_open_v2;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use super::support::*;

/// Vector 1: a seam reporting rc 21 makes `sqlite_open_v2` return
/// `SqliteInitializeFailed { rc: 21 }` and no connection. The refused open creates
/// no file at the requested path. The initialiser runs only on the first result
/// read, so it has not run before the open and has run once after it.
#[test]
fn refused_routed_open_throws_rc21_with_no_handle_and_no_file() {
    let dir = ScratchDir::new("sqlite-init-seam-refused");
    let path = dir.file("refused.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| REFUSED_RC));
    assert_eq!(seam.initialiser_runs(), 0, "the initialiser must not run before the first result read");

    let refusal = with_sqlite_initialize_override(Arc::clone(&seam), || gate_refusal(&path));

    assert_eq!(
        refusal,
        expected_refusal(REFUSED_RC),
        "a seam reporting rc 21 must refuse the open with the typed error"
    );
    assert!(!Path::new(&path).exists(), "a refused open must not create the database file");
    assert_eq!(seam.initialiser_runs(), 1, "the initialiser must run once, on the first result read");
}

/// Vector 2: the seam caches its result. Two opens under one scope are both refused
/// with rc 21, and the initialiser runs once. The seam's own count and the closure's
/// independent counter both read 1, so the second open did not re-run it.
#[test]
fn same_seam_used_twice_stays_at_one_initialiser_run_with_the_same_rc() {
    let dir = ScratchDir::new("sqlite-init-seam-cached");
    let first_path = dir.file("first.sqlite");
    let second_path = dir.file("second.sqlite");
    let closure_runs = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&closure_runs);
    let seam = Arc::new(SqliteInitializeOverride::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        REFUSED_RC
    }));

    let (first, second) = with_sqlite_initialize_override(Arc::clone(&seam), || {
        (gate_refusal(&first_path), gate_refusal(&second_path))
    });

    assert_eq!(first, expected_refusal(REFUSED_RC), "the first open must be refused with rc 21");
    assert_eq!(second, expected_refusal(REFUSED_RC), "the second open must be refused with the cached rc 21");
    assert_eq!(seam.initialiser_runs(), 1, "the seam must run its initialiser once across both opens");
    assert_eq!(closure_runs.load(Ordering::SeqCst), 1, "the initialiser closure must run once across both opens");
    assert!(!Path::new(&first_path).exists(), "the first refused open must not create its file");
    assert!(!Path::new(&second_path).exists(), "the second refused open must not create its file");
}

/// Vector 3: a seam reporting `SQLITE_OK` does not refuse. The open reaches the real
/// connection path: the file is created, and a row written through the connection
/// reads back. So the seam fabricates no error and does not replace the connection.
#[test]
fn zero_seam_does_not_refuse_the_routed_open() {
    let dir = ScratchDir::new("sqlite-init-seam-ok");
    let path = dir.file("healthy.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_OK));

    let opened = with_sqlite_initialize_override(Arc::clone(&seam), || {
        sqlite_open_v2(&path, rusqlite::OpenFlags::default())
    });
    let conn = assert_opens_and_answers(opened, "a seam reporting SQLITE_OK");
    conn.execute_batch(
        "CREATE TABLE seam_probe (x INTEGER NOT NULL); INSERT INTO seam_probe (x) VALUES (7);",
    )
    .expect("a write through the real connection must succeed");
    let stored: i64 = conn
        .query_row("SELECT x FROM seam_probe", [], |row| row.get(0))
        .expect("the row written through the real connection must read back");
    assert_eq!(stored, 7, "the real connection must keep the written row");
    drop(conn);

    assert!(Path::new(&path).exists(), "the real connection path must create the database file");
    assert_eq!(seam.initialiser_runs(), 1, "the seam's initialiser must have run once, on the open");
}
