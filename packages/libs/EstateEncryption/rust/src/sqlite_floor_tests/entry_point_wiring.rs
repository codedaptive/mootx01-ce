// codechi:test zut
//! F7 to F9: the engine gate ahead of `migrate`, `export_encrypted_copy` and
//! `verify_encrypted_copy`.

use crate::*;
use crate::test_support::{entry_names, Scratch};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────────────────
// The wiring: the engine gate ahead of migrate, export and verify (F7 to F9)
// ─────────────────────────────────────────────────────────────────────────────

/// The estate file name every wiring test uses.
const ESTATE: &str = "estate.sqlite";

/// The key every entry-point call uses. The version and cipher checks run before any key is
/// read, so no assertion depends on its value.
const KEY: [u8; 32] = [7u8; 32];

/// The bytes of the file planted inside the directory at `<estate>.encrypting`. A refusal by
/// the version or cipher check must leave it in place, so these bytes must survive the call.
const GUARD_INNER: &[u8] = b"a file inside the directory the version check must leave alone";

/// A small plaintext estate with the four gated tables, one row in `drawers`. The entry
/// points under test refuse before reading any of it, so only its presence and its bytes
/// matter to these tests.
fn plaintext_estate(dir: &Path) -> PathBuf {
    let path = dir.join(ESTATE);
    let conn = sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("create the plaintext estate");
    conn.execute_batch(
        "CREATE TABLE drawers (id INTEGER PRIMARY KEY);
         CREATE TABLE kg_facts (id INTEGER PRIMARY KEY);
         CREATE TABLE tunnels (id INTEGER PRIMARY KEY);
         CREATE TABLE recall_trace (id INTEGER PRIMARY KEY);
         INSERT INTO drawers VALUES (1);",
    )
    .expect("create the gated tables");
    path
}

/// A daemon control whose three seams all count their calls into one counter. A refusal that
/// reaches the daemon at all shows as a non-zero count.
fn counting_daemon(calls: Arc<AtomicUsize>) -> DaemonControl {
    let (is_running_calls, stop_calls, start_calls) = (calls.clone(), calls.clone(), calls);
    DaemonControl::new(
        Box::new(move || {
            is_running_calls.fetch_add(1, Ordering::SeqCst);
            false
        }),
        Box::new(move || {
            stop_calls.fetch_add(1, Ordering::SeqCst);
            true
        }),
        Box::new(move || {
            start_calls.fetch_add(1, Ordering::SeqCst);
            true
        }),
    )
}

/// What F7 to F9 assert. Under `engine`, `migrate`, `export_encrypted_copy` and
/// `verify_encrypted_copy` each refuse with `expected`, and each leaves the filesystem and the
/// daemon exactly as it was.
///
/// A directory is planted at `<estate>.encrypting`. If the encrypting-path guard ran before the
/// version and cipher checks, `migrate` would refuse with `EncryptingPathIsDirectory` instead,
/// so the expected error proves the checks come first.
///
/// `verify_encrypted_copy` is given an existing copy, made by the live export before any
/// override is set. Verification deletes a copy it condemns, so a refusal that reached the
/// verification gate would remove that copy, and the byte comparison catches it.
fn assert_refused_without_change(tag: &str, engine: LinkedEngine, expected: MigrationError) {
    let scratch = Scratch::new(tag);
    let dir = scratch.path();
    let estate = plaintext_estate(dir);

    let guard_dir = dir.join(format!("{ESTATE}.encrypting"));
    std::fs::create_dir(&guard_dir).expect("plant the directory at <estate>.encrypting");
    std::fs::write(guard_dir.join("inner"), GUARD_INNER)
        .expect("write the file inside the planted directory");

    let copy = dir.join("verify-copy.sqlite");
    export_encrypted_copy(&estate, &copy, &KEY)
        .expect("the live export must succeed before any override is set");

    let estate_bytes = std::fs::read(&estate).expect("read the estate");
    let copy_bytes = std::fs::read(&copy).expect("read the copy");
    let listing = entry_names(dir);
    let daemon_calls = Arc::new(AtomicUsize::new(0));
    let daemon = counting_daemon(daemon_calls.clone());

    // migrate
    let refusal = with_linked_engine_override(engine.clone(), || {
        migrate(&estate, &KEY, &daemon, &default_trash())
    })
    .err();
    assert_eq!(refusal, Some(expected.clone()), "migrate: the refusal");
    assert_eq!(
        daemon_calls.load(Ordering::SeqCst),
        0,
        "migrate: the daemon was queried or stopped before the refusal"
    );
    assert_eq!(
        std::fs::read(&estate).expect("read the estate"),
        estate_bytes,
        "migrate: the estate changed"
    );
    assert_eq!(entry_names(dir), listing, "migrate: an entry was created or removed");
    assert_eq!(
        std::fs::read(guard_dir.join("inner")).expect("read the planted file"),
        GUARD_INNER,
        "migrate: the planted directory's contents changed"
    );

    // export_encrypted_copy
    let destination = dir.join("export.sqlite");
    let refusal =
        with_linked_engine_override(engine.clone(), || export_encrypted_copy(&estate, &destination, &KEY))
            .err();
    assert_eq!(refusal, Some(expected.clone()), "export_encrypted_copy: the refusal");
    assert!(!destination.exists(), "export_encrypted_copy: the destination was created");
    assert_eq!(entry_names(dir), listing, "export_encrypted_copy: an entry was created or removed");

    // verify_encrypted_copy
    let refusal =
        with_linked_engine_override(engine, || verify_encrypted_copy(&estate, &copy, &KEY)).err();
    assert_eq!(refusal, Some(expected), "verify_encrypted_copy: the refusal");
    assert_eq!(
        std::fs::read(&copy).expect("the copy must still exist after the refusal"),
        copy_bytes,
        "verify_encrypted_copy: the copy changed or was deleted"
    );
    assert_eq!(
        daemon_calls.load(Ordering::SeqCst),
        0,
        "verify_encrypted_copy: the daemon was queried or stopped"
    );
}

/// F7: a version below the floor refuses all three entry points before any work. The override
/// reports `floor - 1` with a cipher, so only the version check fails.
#[test]
fn f07_version_below_floor_refuses_all_three_entry_points_without_change() {
    let linked = SQLITE_VERSION_FLOOR - 1;
    assert_refused_without_change(
        "f07",
        LinkedEngine { version_number: linked, cipher_version: Some("x".to_string()) },
        MigrationError::SqliteVersionBelowFloor { linked, floor: SQLITE_VERSION_FLOOR },
    );
}

/// F8: an empty cipher with a version at the floor refuses all three entry points before any
/// work. Only the cipher check fails.
#[test]
fn f08_empty_cipher_refuses_all_three_entry_points_without_change() {
    assert_refused_without_change(
        "f08",
        LinkedEngine {
            version_number: SQLITE_VERSION_FLOOR,
            cipher_version: Some(String::new()),
        },
        MigrationError::CipherNotLinked,
    );
}

/// F9: when both checks fail, the version error is the one reported, because the version check
/// runs first. Both a missing cipher (nil) and an empty cipher are exercised.
#[test]
fn f09_both_bad_reports_the_version_error_first() {
    let linked = SQLITE_VERSION_FLOOR - 1;
    let expected = MigrationError::SqliteVersionBelowFloor { linked, floor: SQLITE_VERSION_FLOOR };

    for cipher_version in [Some(String::new()), None] {
        let engine = LinkedEngine { version_number: linked, cipher_version: cipher_version.clone() };
        assert_eq!(
            with_linked_engine_override(engine.clone(), check_linked_engine),
            Err(expected.clone()),
            "check_linked_engine with cipher {cipher_version:?}"
        );
        assert_refused_without_change(
            &format!("f09-{}", cipher_version.is_some()),
            engine,
            expected.clone(),
        );
    }
}
