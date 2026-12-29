// codechi:test zut
//! T1 to T7: a recorded initialization failure refuses every routed open, unchanged and
//! without creating a file.

use crate::*;
use super::support::*;
use crate::test_support::Scratch;
use rusqlite::ffi::{SQLITE_NOMEM, SQLITE_OK};
use std::sync::{Arc, Mutex};

/// T1: both opens refuse without creating the file, and the initialiser runs once.
#[test]
fn t1_refuses_after_a_recorded_failure() {
    let dir = Scratch::new("t1");
    let path = dir.0.join("refused.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| SQLITE_NOMEM));

    with_sqlite_initialize_override(Arc::clone(&seam), || {
        for attempt in 1..=2 {
            let result = sqlite_open_v2(&path, rusqlite::OpenFlags::default());
            assert_eq!(
                result.err(),
                Some(refusal(SQLITE_NOMEM)),
                "attempt {attempt}: the open did not return the initialization refusal"
            );
            assert!(
                !path.exists(),
                "attempt {attempt}: a refused open created {}",
                path.display()
            );
        }
    });
    assert_eq!(
        seam.initialiser_runs(),
        1,
        "the initialiser must run exactly once"
    );
}

/// T2: the initialiser sees no file; only the subsequent successful open creates it.
#[test]
fn t2_initialises_before_it_opens() {
    let dir = Scratch::new("t2");
    let path = dir.0.join("first.sqlite");
    let existed = Arc::new(Mutex::new(None));
    let observed = Arc::clone(&existed);
    let observed_path = path.clone();
    let seam = Arc::new(SqliteInitializeOverride::new(move || {
        *observed.lock().unwrap() = Some(observed_path.exists());
        SQLITE_OK
    }));

    let conn = with_sqlite_initialize_override(Arc::clone(&seam), || {
        sqlite_open_v2(&path, rusqlite::OpenFlags::default())
    })
    .expect("initialization succeeds")
    .expect("the database opens");
    assert_eq!(
        *existed.lock().unwrap(),
        Some(false),
        "the file existed, or the initialiser did not run, when it ran"
    );
    assert!(
        path.exists(),
        "the open created no file at {}",
        path.display()
    );
    assert_eq!(
        seam.initialiser_runs(),
        1,
        "the initialiser must run exactly once"
    );
    drop(conn);
}

/// T3: the rc-7 message is byte-identical to the pinned Swift message.
#[test]
fn t3_message_is_pinned() {
    let expected = "SQLite failed to initialise in this process (rc=7); every open routed through \
        sqliteOpenV2 is refused until the process restarts, and nothing was opened";
    let text = refusal(7).to_string();
    assert_eq!(text.as_bytes(), expected.as_bytes(), "text: {text}");
}

/// T4: the live result succeeds and an in-memory connection opens, without a seam.
#[test]
fn t4_live_sq_lite_opens() {
    assert_eq!(
        sqlite_initialize_result(),
        SQLITE_OK,
        "the live SQLite must initialise"
    );
    let _conn = sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("the live SQLite initializes")
        .expect("the in-memory database opens");
}

/// T5: `open_raw` returns the refusal unchanged, before a file exists.
#[test]
fn t5_open_raw_routes_through_the_refusal() {
    let dir = Scratch::new("t5");
    let path = dir.0.join("raw.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| SQLITE_NOMEM));

    let result = with_sqlite_initialize_override(seam, || open_raw(&path, None));
    assert_eq!(
        result.err(),
        Some(refusal(SQLITE_NOMEM)),
        "open_raw must propagate the refusal unchanged"
    );
    assert!(
        !path.exists(),
        "a refused open_raw created {}",
        path.display()
    );
}

/// T6: with no linked-engine override, the live cipher read propagates the refusal.
#[test]
fn t6_linked_engine_check_routes_through_the_refusal() {
    assert!(LINKED_ENGINE_OVERRIDE.with(|cell| cell.borrow().is_none()));
    let seam = Arc::new(SqliteInitializeOverride::new(|| SQLITE_NOMEM));

    let result = with_sqlite_initialize_override(seam, check_linked_engine);
    assert_eq!(
        result,
        Err(refusal(SQLITE_NOMEM)),
        "the linked-engine check must propagate the refusal unchanged"
    );
}

/// T7: a valid encrypted manifest reaches SQLite and propagates the refusal,
/// rather than returning an unreadable-manifest error.
#[test]
fn t7_manifest_check_routes_through_the_refusal() {
    let dir = Scratch::new("t7");
    let manifest = concat!(
        "{\"fileVersion\":1,\"name\":\"default\",\"schemaVersion\":1,",
        "\"formatVersion\":{\"major\":1,\"minor\":8},\"encryption\":\"encrypted\",",
        "\"created\":\"2026-10-17T00:00:00Z\"}"
    );
    std::fs::write(dir.0.join("estate.json"), manifest).expect("write the valid manifest");
    let seam = Arc::new(SqliteInitializeOverride::new(|| SQLITE_NOMEM));

    let result = with_sqlite_initialize_override(seam, || encrypted_estate_in(&dir.0));
    assert_eq!(
        result,
        Err(refusal(SQLITE_NOMEM)),
        "the manifest check must propagate the refusal unchanged"
    );
}
