// codechi:test rit
//! Vectors 4-6: a seam scope is removed on exit, restores the outer seam, and stays on its thread.

use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
use persistence_kit::sqlite_open_v2;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::thread;
use super::support::*;

/// Vector 4a: when the scope returns, the override no longer applies. The open that
/// the scope refused now succeeds, so the refusal did not leak past the scope.
#[test]
fn scope_removes_the_seam_on_normal_exit() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| REFUSED_RC));

    let inside = with_sqlite_initialize_override(Arc::clone(&seam), || gate_refusal(":memory:"));
    assert_eq!(inside, expected_refusal(REFUSED_RC), "the scope must refuse the open");

    let after = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default());
    assert_opens_and_answers(after, "the same open after the scope returns");
}

/// Vector 4b: a panic inside the scope unwinds through the drop guard, which removes
/// the override. The refused open happens before the panic, so the override is shown
/// live at that point. The same open then succeeds after `catch_unwind` returns.
///
/// The refusal is stored in a local outside the closure rather than asserted inside
/// it. An assertion inside would be caught by `catch_unwind` and could not fail the
/// test.
#[test]
fn scope_removes_the_seam_when_the_operation_throws() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| REFUSED_RC));
    let mut refused_inside = None;

    let outcome = catch_unwind(AssertUnwindSafe(|| {
        with_sqlite_initialize_override(Arc::clone(&seam), || -> () {
            refused_inside = Some(gate_refusal(":memory:"));
            panic!("the scope panics after its refused open");
        })
    }));

    assert_eq!(
        refused_inside,
        Some(expected_refusal(REFUSED_RC)),
        "the override must be live inside the scope before the panic"
    );
    assert!(outcome.is_err(), "the panic must propagate out of the scope");
    assert_opens_and_answers(
        sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()),
        "the same open after a panic inside the scope",
    );
}

/// Vector 5: nested scopes. The inner seam's rc (14) replaces the outer seam's rc
/// (21) while the inner scope is live. The outer seam has not been read when the
/// inner open runs, so its initialiser has not run, and the zero count shows the
/// inner open never consulted the outer seam. When the inner scope returns, the outer
/// seam is restored and its rc (21) is returned.
#[test]
fn nested_scope_restores_the_outer_seam() {
    const OUTER_RC: i32 = 21;
    const INNER_RC: i32 = 14;
    let outer = Arc::new(SqliteInitializeOverride::new(|| OUTER_RC));
    let inner = Arc::new(SqliteInitializeOverride::new(|| INNER_RC));

    with_sqlite_initialize_override(Arc::clone(&outer), || {
        with_sqlite_initialize_override(Arc::clone(&inner), || -> () {
            assert_eq!(
                gate_refusal(":memory:"),
                expected_refusal(INNER_RC),
                "the inner scope must replace the outer rc with its own"
            );
        });
        assert_eq!(
            outer.initialiser_runs(),
            0,
            "the inner scope's open must not consult the outer seam, so its initialiser has not run"
        );
        assert_eq!(
            gate_refusal(":memory:"),
            expected_refusal(OUTER_RC),
            "the outer seam must be restored when the inner scope returns"
        );
    });

    assert_eq!(inner.initialiser_runs(), 1, "the inner scope's open must run the inner initialiser once");
    assert_eq!(outer.initialiser_runs(), 1, "the outer initialiser runs once, on the read after the inner scope");
    assert_opens_and_answers(
        sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()),
        "the same open after both scopes return",
    );
}

/// Vector 5b: an inner scope that fails restores the outer seam, not the absence of
/// one. The inner seam (rc 14) is shown live before its closure panics; the panic is
/// caught inside the outer scope, and the next open there is refused with the outer
/// rc (21). After the outer scope returns, the same open is let through. Rust's
/// failing inner scope is a panic where the Swift twin's throws.
///
/// The inner refusal is stored in a local outside the panicking closure rather than
/// asserted inside it, so `catch_unwind` cannot swallow a failed assertion.
#[test]
fn throwing_inner_scope_restores_the_outer_seam() {
    const OUTER_RC: i32 = 21;
    const INNER_RC: i32 = 14;
    let outer = Arc::new(SqliteInitializeOverride::new(|| OUTER_RC));
    let inner = Arc::new(SqliteInitializeOverride::new(|| INNER_RC));

    with_sqlite_initialize_override(Arc::clone(&outer), || {
        let mut refused_inside = None;
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            with_sqlite_initialize_override(Arc::clone(&inner), || -> () {
                refused_inside = Some(gate_refusal(":memory:"));
                panic!("the inner scope panics after its refused open");
            })
        }));

        assert!(outcome.is_err(), "the inner scope's panic must propagate to catch_unwind");
        assert_eq!(
            refused_inside,
            Some(expected_refusal(INNER_RC)),
            "the inner seam must be live inside the inner scope before the panic"
        );
        assert_eq!(
            gate_refusal(":memory:"),
            expected_refusal(OUTER_RC),
            "the outer seam must be in force again after the inner scope panics"
        );
    });

    assert_opens_and_answers(
        sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()),
        "the same open after the outer scope returns",
    );
}

/// Vector 6: a thread spawned inside the scope is not refused. The calling thread is
/// refused inside the same scope, which shows the override was live on it. Spawned
/// threads do not inherit the thread-local override. So the spawned thread's open
/// reaches the real connection path and answers, although the same open on the
/// calling thread is refused.
#[test]
fn detached_task_does_not_inherit_the_seam() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| REFUSED_RC));

    with_sqlite_initialize_override(Arc::clone(&seam), || {
        assert_eq!(
            gate_refusal(":memory:"),
            expected_refusal(REFUSED_RC),
            "the calling thread must be refused inside the scope"
        );
        let spawned = thread::spawn(|| sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()))
            .join()
            .expect("the spawned thread must not panic");
        assert_opens_and_answers(
            spawned,
            "a thread spawned inside the scope must not inherit the override and must not be refused",
        );
    });
}
