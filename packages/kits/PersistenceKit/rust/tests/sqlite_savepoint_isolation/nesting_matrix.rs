// codechi:test zit
//! The nesting matrix, each case crossed with an unrelated thread.

use persistence_kit::{IsolationLevel, Storage, StorageError};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use super::support::*;

// ─────────────────────────────────────────────────────────────────────
// Nesting matrix.
// ─────────────────────────────────────────────────────────────────────

/// Two levels of nesting, both succeeding, with a concurrent unrelated
/// bracket from a second thread. B's block opens only after A's COMMIT has
/// finished: a separate connection sees A's last row, `level2`, committed as
/// B's first step.
#[test]
fn sqlite_two_levels_of_nesting_isolates_unrelated_thread() {
    let storage = make_storage();
    let a_open_barrier = Arc::new(Barrier::new(2));
    let a_open_barrier_a = a_open_barrier.clone();

    let sequence = Arc::new(AtomicU64::new(0));
    let storage_b = storage.clone();
    let b_handle = run_independent_bracket(storage_b, committed_reader(&storage), a_open_barrier, sequence.clone(), "independent-two-level", Some("level2"));

    let a_closing_seq = {
        let storage = storage.clone();
        thread::spawn(move || {
            let mut closing_seq = 0;
            storage
                .transaction(IsolationLevel::Serializable, &mut |tx| {
                    let rows = tx.row_store();
                    rows.insert("items", row("level1"))?;
                    // Level 2: a nested block, released into level 1.
                    storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                        nested.row_store().insert("items", row("level2")).map(|_| ())
                    })?;
                    a_open_barrier_a.wait();
                    await_foreign_bracket(&storage);
                    closing_seq = sequence.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
                .expect("two-level commit");
            closing_seq
        })
        .join()
        .expect("thread A panicked")
    };
    let (b_opening_seq, b_saw_a_committed) = b_handle.join().expect("thread B panicked");

    let names = names_in(&storage);
    assert!(names.contains(&"level1".to_string()));
    assert!(names.contains(&"level2".to_string()));
    assert!(
        names.contains(&"independent-two-level".to_string()),
        "thread B's row must survive; got {names:?}"
    );
    assert!(
        b_opening_seq > a_closing_seq,
        "B must not open until A's two-level bracket fully closes \
         (B opening sequence {b_opening_seq}, A closing sequence {a_closing_seq})"
    );
    assert_eq!(
        b_saw_a_committed,
        Some(1),
        "B's block opened before A's COMMIT finished: a separate connection did \
         not see A's last row 'level2' committed"
    );
}

/// Inner failure with outer success: the inner scope's rollback must not
/// touch the outer scope's already-written rows, and the outer commit must
/// still land — alongside a concurrent unrelated bracket. B's block opens
/// only after A's COMMIT has finished: a separate connection sees A's last
/// row, `outer-success-post`, committed as B's first step.
#[test]
fn sqlite_inner_failure_outer_success_isolates_unrelated_thread() {
    let storage = make_storage();
    let a_open_barrier = Arc::new(Barrier::new(2));
    let a_open_barrier_a = a_open_barrier.clone();

    let sequence = Arc::new(AtomicU64::new(0));
    let storage_b = storage.clone();
    let b_handle = run_independent_bracket(storage_b, committed_reader(&storage), a_open_barrier, sequence.clone(), "independent-inner-fail", Some("outer-success-post"));

    let a_closing_seq = {
        let storage = storage.clone();
        thread::spawn(move || {
            let mut closing_seq = 0;
            storage
                .transaction(IsolationLevel::Serializable, &mut |tx| {
                    let rows = tx.row_store();
                    rows.insert("items", row("outer-success-pre"))?;
                    // Nested scope that fails: a nested transaction() block (SAVEPOINT).
                    let inner = storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                        nested.row_store().insert("items", row("inner-doomed"))?;
                        Err(StorageError::BackendError { underlying: "inner scope fails".into() })
                    });
                    assert!(inner.is_err(), "the nested block must surface its Err");
                    rows.insert("items", row("outer-success-post"))?;
                    a_open_barrier_a.wait();
                    await_foreign_bracket(&storage);
                    closing_seq = sequence.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
                .expect("outer must still succeed");
            closing_seq
        })
        .join()
        .expect("thread A panicked")
    };
    let (b_opening_seq, b_saw_a_committed) = b_handle.join().expect("thread B panicked");

    let names = names_in(&storage);
    assert!(names.contains(&"outer-success-pre".to_string()));
    assert!(names.contains(&"outer-success-post".to_string()));
    assert!(!names.contains(&"inner-doomed".to_string()));
    assert!(
        names.contains(&"independent-inner-fail".to_string()),
        "thread B's row must survive; got {names:?}"
    );
    assert!(
        b_opening_seq > a_closing_seq,
        "B must not open until A's bracket fully closes \
         (B opening sequence {b_opening_seq}, A closing sequence {a_closing_seq})"
    );
    assert_eq!(
        b_saw_a_committed,
        Some(1),
        "B's block opened before A's COMMIT finished: a separate connection did \
         not see A's last row 'outer-success-post' committed"
    );
}

/// Outer failure discarding a successful inner scope: the inner scope's
/// release merges into the outer bracket (not durable on its own), so the
/// outer rollback must discard it too — alongside a concurrent unrelated
/// bracket, which must survive independently of A's rollback. Committed data
/// cannot tell A's rollback from a COMMIT not yet made, so this test reads
/// none: B's row surviving A's rollback is what fails if B was absorbed as a
/// savepoint into A, and the sequence numbers order B after A's last
/// in-callback step.
#[test]
fn sqlite_outer_failure_discards_inner_and_isolates_unrelated_thread() {
    let storage = make_storage();
    let a_open_barrier = Arc::new(Barrier::new(2));
    let a_open_barrier_a = a_open_barrier.clone();

    let sequence = Arc::new(AtomicU64::new(0));
    let storage_b = storage.clone();
    let b_handle = run_independent_bracket(storage_b, committed_reader(&storage), a_open_barrier, sequence.clone(), "independent-outer-fail", None);

    let a_closing_seq = {
        let storage = storage.clone();
        thread::spawn(move || {
            let mut closing_seq = 0;
            let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
                let rows = tx.row_store();
                rows.insert("items", row("doomed-outer"))?;
                // A nested block, released into the (still open) outer.
                storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                    nested.row_store().insert("items", row("doomed-inner-released")).map(|_| ())
                })?;
                a_open_barrier_a.wait();
                await_foreign_bracket(&storage);
                closing_seq = sequence.fetch_add(1, Ordering::SeqCst);
                Err(StorageError::BackendError {
                    underlying: "intentional outer rollback".into(),
                })
            });
            assert!(result.is_err(), "outer block must surface its Err");
            closing_seq
        })
        .join()
        .expect("thread A panicked")
    };
    let (b_opening_seq, _) = b_handle.join().expect("thread B panicked");

    let names = names_in(&storage);
    assert!(
        !names.contains(&"doomed-outer".to_string()),
        "outer rollback must discard the outer scope's own write; got {names:?}"
    );
    assert!(
        !names.contains(&"doomed-inner-released".to_string()),
        "outer rollback must discard the released-but-not-yet-committed \
         inner scope too; got {names:?}"
    );
    assert!(
        names.contains(&"independent-outer-fail".to_string()),
        "thread B's independently committed row must survive A's outer \
         rollback; got {names:?}"
    );
    assert!(
        b_opening_seq > a_closing_seq,
        "B must not open until A's bracket fully closes \
         (B opening sequence {b_opening_seq}, A closing sequence {a_closing_seq})"
    );
}

/// Sequential sibling inner scopes: two nested brackets opened one after
/// the other (not overlapping) inside the same outer bracket. The first
/// sibling's release must survive; the second sibling's rollback must not
/// touch the first sibling's or the outer's writes — alongside a
/// concurrent unrelated bracket. B's block opens only after A's COMMIT has
/// finished: a separate connection sees A's committed row,
/// `sibling-a-committed`, as B's first step.
#[test]
fn sqlite_sequential_sibling_inner_scopes_isolate_unrelated_thread() {
    let storage = make_storage();
    let a_open_barrier = Arc::new(Barrier::new(2));
    let a_open_barrier_a = a_open_barrier.clone();

    let sequence = Arc::new(AtomicU64::new(0));
    let storage_b = storage.clone();
    let b_handle = run_independent_bracket(storage_b, committed_reader(&storage), a_open_barrier, sequence.clone(), "independent-siblings", Some("sibling-a-committed"));

    let a_closing_seq = {
        let storage = storage.clone();
        thread::spawn(move || {
            let mut closing_seq = 0;
            storage
                .transaction(IsolationLevel::Serializable, &mut |_tx| {
                    // Sibling A: a nested block that releases first.
                    storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                        nested.row_store().insert("items", row("sibling-a-committed")).map(|_| ())
                    })?;

                    // Sibling B, opened after A closed, fails: a nested transaction() block (SAVEPOINT).
                    let inner = storage.transaction(IsolationLevel::Serializable, &mut |nested| {
                        nested.row_store().insert("items", row("sibling-b-rolled-back"))?;
                        Err(StorageError::BackendError { underlying: "inner scope fails".into() })
                    });
                    assert!(inner.is_err(), "the nested block must surface its Err");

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
    assert!(names.contains(&"sibling-a-committed".to_string()));
    assert!(!names.contains(&"sibling-b-rolled-back".to_string()));
    assert!(
        names.contains(&"independent-siblings".to_string()),
        "thread B's row must survive; got {names:?}"
    );
    assert!(
        b_opening_seq > a_closing_seq,
        "B must not open until A's bracket fully closes \
         (B opening sequence {b_opening_seq}, A closing sequence {a_closing_seq})"
    );
    assert_eq!(
        b_saw_a_committed,
        Some(1),
        "B's block opened before A's COMMIT finished: a separate connection did \
         not see A's last row 'sibling-a-committed' committed"
    );
}
