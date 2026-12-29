// codechi:test zit
//! An inner failure preserves the outer scope and the unrelated thread.

use persistence_kit::{IsolationLevel, Storage, StorageError};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use super::support::*;

// ─────────────────────────────────────────────────────────────────────
// Nesting atomicity and cross-thread isolation.
//
// Nest transaction scopes, fail the inner one, and assert the outer scope's
// atomicity guarantee. The same-thread nesting isolates the inner failure: the
// `outer_a`/`outer_c` present and `inner_b` absent assertions below. The
// cross-thread case needs the coordinator: without it, B's independent commit is
// absorbed into A's still-open transaction and is not safe from A's later operations.
// B's block opens only after A's COMMIT has finished: a separate connection
// sees A's last row, `outer-c`, committed as B's first step.
// ─────────────────────────────────────────────────────────────────────
#[test]
fn sqlite_inner_failure_preserves_outer_and_unrelated_thread_isolation() {
    let storage = make_storage();
    let a_open_barrier = Arc::new(Barrier::new(2));
    let a_open_barrier_a = a_open_barrier.clone();

    let sequence = Arc::new(AtomicU64::new(0));
    let storage_b = storage.clone();
    let b_handle = run_independent_bracket(storage_b, committed_reader(&storage), a_open_barrier, sequence.clone(), "independent-b", Some("outer-c"));

    let a_closing_seq = {
        let storage = storage.clone();
        thread::spawn(move || {
            let mut closing_seq = 0;
            storage
                .transaction(IsolationLevel::Serializable, &mut |tx| {
                    let rows = tx.row_store();
                    rows.insert("items", row("outer-a"))?;
                    // Nested scope that fails: a nested transaction() block (SAVEPOINT).
                    let inner = storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                        nested.row_store().insert("items", row("inner-b"))?;
                        Err(StorageError::BackendError { underlying: "inner scope fails".into() })
                    });
                    assert!(inner.is_err(), "the nested block must surface its Err");
                    rows.insert("items", row("outer-c"))?;
                    // Keep A's bracket open until B is observed at the gate.
                    a_open_barrier_a.wait();
                    await_foreign_bracket(&storage);
                    closing_seq = sequence.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
                .expect("outer commit");
            closing_seq
        })
        .join()
        .expect("thread A panicked")
    };

    let (b_opening_seq, b_saw_a_committed) = b_handle.join().expect("thread B panicked");

    let names = names_in(&storage);
    assert!(names.contains(&"outer-a".to_string()));
    assert!(names.contains(&"outer-c".to_string()));
    assert!(
        !names.contains(&"inner-b".to_string()),
        "inner rollback must not leave inner-b visible; got {names:?}"
    );
    assert!(
        names.contains(&"independent-b".to_string()),
        "thread B's independently committed row must survive; got {names:?}"
    );
    assert!(
        b_opening_seq > a_closing_seq,
        "thread B's transaction() block must not start until thread A's \
         transaction() bracket has fully closed — B opening sequence {b_opening_seq}, \
         A closing sequence {a_closing_seq} (B opened before A closed: B's bracket \
         was silently absorbed into A's still-open transaction instead of \
         being serialized behind it)"
    );
    assert_eq!(
        b_saw_a_committed,
        Some(1),
        "B's block opened before A's COMMIT finished: a separate connection did \
         not see A's last row 'outer-c' committed"
    );
}
