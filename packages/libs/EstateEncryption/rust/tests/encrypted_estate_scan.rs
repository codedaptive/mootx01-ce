// codechi:test zut
//! Integration tests for the encrypted-estate scan, `encrypted_estate_in` (SPEC § 8.6
//! step 3; R-78; R-92, no widening). The scan decides whether a key directory
//! already holds an encrypted estate, and so whether an install key may be created
//! there. These tests call the entry point through the crate root in the default lane:
//! no `harness-keyfile` feature and no environment variable.
//!
//! One test per vector V1 to V12 of the cross-port contract. The fixtures are the same
//! in both ports: CIPHERTEXT (32 non-zero bytes that do not begin with the SQLite
//! magic), PLAINTEXT (the 16-byte magic `SQLite format 3\0` followed by zeros) and
//! EMPTY (a zero-length file). The scan returns the lowest blocking direct entry by
//! raw name bytes, or `None`. A manifest blocks when its top-level `encryption` is the
//! string `"encrypted"`. A database blocks when its name ends `.sqlite` and it
//! classifies as ciphertext. V12 is unix-only, because it needs a mode-000 directory,
//! and it is skipped under euid 0, where such a directory is still listable.
//!
//! Run them with `make test-one DIR=packages/libs/EstateEncryption/rust`. A bare
//! `cargo test` is a bypass: it builds into a stray target directory.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use estate_encryption::encrypted_estate_in;
// Only V12 names the error type, and V12 is unix-only; gating the import keeps the
// Windows `--all-targets` check free of an unused-import warning.
#[cfg(unix)]
use estate_encryption::MigrationError;
// Only `skip_if_root` calls it, and that is unix-only. The gate matches the caller.
#[cfg(unix)]
use crate::common::announce_skip;

/// Distinguishes scratch directories created by tests running in parallel in one
/// process. The process id distinguishes runs; the counter distinguishes calls.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// The ciphertext fixture: 32 bytes, all non-zero, with no SQLite magic at the
/// start, so the classifier reads an estate database holding these bytes as
/// ciphertext.
const CIPHERTEXT: [u8; 32] = [0xA5; 32];

/// The SQLite file-header magic, 16 bytes including the trailing NUL. A file that
/// begins with it classifies as plaintext.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// A 32-byte key file, the shape of `db.key`. The scan does not read it, so its
/// bytes only need to be a plausible key.
const KEY: [u8; 32] = [0x5A; 32];

/// A fresh directory under the system temp directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Creates an empty directory named for `test`. The name holds the process id
    /// and a per-call counter, so parallel tests never share a directory. A leftover
    /// from an earlier run that died before its cleanup is replaced.
    fn new(test: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "estate-encrypted-scan-{}-{}-{test}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// The directory's path.
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    /// Restores owner access before removal. V12 leaves its directory at mode 000,
    /// which `remove_dir_all` cannot empty, so a test that panics before V12 restores
    /// the mode itself would otherwise leave the tree behind.
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
        }
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The plaintext fixture: the SQLite magic followed by 4096 zero bytes. The
/// classifier reads only the header, so the zeros do not affect the result.
fn plaintext_bytes() -> Vec<u8> {
    let mut bytes = SQLITE_MAGIC.to_vec();
    bytes.resize(SQLITE_MAGIC.len() + 4096, 0);
    bytes
}

/// Writes `bytes` to the file `name` inside `dir`.
fn write(dir: &Path, name: &str, bytes: &[u8]) {
    std::fs::write(dir.join(name), bytes).expect("write a fixture file");
}

/// Runs the scan on `dir` and returns its answer. A scan error is a test failure,
/// because every vector except V12 expects a value.
fn scan(dir: &Path) -> Option<String> {
    encrypted_estate_in(dir)
        .unwrap_or_else(|e| panic!("encrypted_estate_in({}) failed: {e:?}", dir.display()))
}

/// V1: a fresh empty directory holds no estate, so the scan returns `None`.
#[test]
fn v01_fresh_empty_directory_holds_nothing() {
    let scratch = Scratch::new("v01-empty");
    assert_eq!(scan(scratch.path()), None);
}

/// V2: a directory holding only a 32-byte `db.key` and a `notes.txt` has no blocking
/// entry. The key file and the notes are not estate evidence, so the scan returns
/// `None`.
#[test]
fn v02_key_file_and_notes_do_not_block() {
    let scratch = Scratch::new("v02-key-notes");
    write(scratch.path(), "db.key", &KEY);
    write(scratch.path(), "notes.txt", b"nothing to see here");
    assert_eq!(scan(scratch.path()), None);
}

/// V3: an `estate.json` whose top-level `encryption` member is the string
/// `"encrypted"` blocks, and the scan names it.
#[test]
fn v03_encrypted_manifest_blocks_and_is_named() {
    let scratch = Scratch::new("v03-manifest-encrypted");
    write(scratch.path(), "estate.json", br#"{"encryption":"encrypted"}"#);
    assert_eq!(scan(scratch.path()).as_deref(), Some("estate.json"));
}

/// V4: an `estate.json` whose `encryption` member is `"plaintext"` does not block.
/// Only the exact value `"encrypted"` is evidence, so the scan returns `None`.
#[test]
fn v04_plaintext_manifest_does_not_block() {
    let scratch = Scratch::new("v04-manifest-plaintext");
    write(scratch.path(), "estate.json", br#"{"encryption":"plaintext"}"#);
    assert_eq!(scan(scratch.path()), None);
}

/// V5: an `estate.sqlite` holding ciphertext blocks, and the scan names it.
#[test]
fn v05_ciphertext_sqlite_blocks_and_is_named() {
    let scratch = Scratch::new("v05-sqlite-ciphertext");
    write(scratch.path(), "estate.sqlite", &CIPHERTEXT);
    assert_eq!(scan(scratch.path()).as_deref(), Some("estate.sqlite"));
}

/// V6: an `estate.sqlite` that begins with the SQLite magic is plaintext, so it does
/// not block. The scan returns `None`.
#[test]
fn v06_plaintext_sqlite_does_not_block() {
    let scratch = Scratch::new("v06-sqlite-plaintext");
    write(scratch.path(), "estate.sqlite", &plaintext_bytes());
    assert_eq!(scan(scratch.path()), None);
}

/// V7: a zero-length `estate.sqlite` classifies as empty, not ciphertext, so it does
/// not block. The scan returns `None`.
#[test]
fn v07_empty_sqlite_does_not_block() {
    let scratch = Scratch::new("v07-sqlite-empty");
    write(scratch.path(), "estate.sqlite", &[]);
    assert_eq!(scan(scratch.path()), None);
}

/// V8: ciphertext under a name the scan does not read does not block. The three
/// names are `estate.sqlite3`, `estate.db` and `estate.sqlite.encrypting`. Each is
/// checked alone in its own directory, then all three are checked together in one.
/// The suffix test is `.sqlite` only, so none of these names is an estate database.
#[test]
fn v08_ciphertext_under_other_names_does_not_block() {
    let scratch = Scratch::new("v08-other-names");
    for name in ["estate.sqlite3", "estate.db", "estate.sqlite.encrypting"] {
        let dir = scratch.path().join(format!("alone-{name}"));
        std::fs::create_dir(&dir).expect("create the case directory");
        write(&dir, name, &CIPHERTEXT);
        assert_eq!(scan(&dir), None, "{name} alone must not block");
    }
    let all = scratch.path().join("all-three");
    std::fs::create_dir(&all).expect("create the case directory");
    write(&all, "estate.sqlite3", &CIPHERTEXT);
    write(&all, "estate.db", &CIPHERTEXT);
    write(&all, "estate.sqlite.encrypting", &CIPHERTEXT);
    assert_eq!(scan(&all), None, "all three names together must not block");
}

/// V9: three `.sqlite` files, with `a.sqlite` plaintext and `b.sqlite` and
/// `c.sqlite` ciphertext, block on the lowest blocking name by raw bytes. The scan
/// names `b.sqlite`. The files are written in the order c, b, a, so the result does
/// not depend on the order the directory listing returns.
#[test]
fn v09_lowest_blocking_sqlite_by_bytes_is_named() {
    let scratch = Scratch::new("v09-lowest-sqlite");
    write(scratch.path(), "c.sqlite", &CIPHERTEXT);
    write(scratch.path(), "b.sqlite", &CIPHERTEXT);
    write(scratch.path(), "a.sqlite", &plaintext_bytes());
    assert_eq!(scan(scratch.path()).as_deref(), Some("b.sqlite"));
}

/// V10: when an encrypted `estate.json` and a ciphertext `estate.sqlite` both block,
/// the scan names the lower one by raw bytes. `estate.json` sorts before
/// `estate.sqlite`, because `j` precedes `s`, so the scan names `estate.json`.
#[test]
fn v10_manifest_outranks_database_by_bytes() {
    let scratch = Scratch::new("v10-manifest-and-sqlite");
    write(scratch.path(), "estate.json", br#"{"encryption":"encrypted"}"#);
    write(scratch.path(), "estate.sqlite", &CIPHERTEXT);
    assert_eq!(scan(scratch.path()).as_deref(), Some("estate.json"));
}

/// V11: a directory that does not exist holds no estate, so the scan returns `None`.
/// The path is a child of a real temp directory that is never created.
#[test]
fn v11_missing_directory_holds_nothing() {
    let scratch = Scratch::new("v11-missing");
    let missing = scratch.path().join("not-created");
    assert!(!missing.exists(), "the fixture path must not exist");
    assert_eq!(scan(&missing), None);
}

/// Skips a test when this process runs as root (euid 0), and returns `true` when the
/// caller should return at once. Root lists a directory whatever its mode, so V12
/// cannot produce the unlistable case there. The check is the same as `skip_if_root`
/// in `src/skip_if_root.rs` (through `src/running_as_root.rs`), repeated here because
/// the test program is a separate crate from the
/// library and cannot import it. The crate takes no libc dependency, so `geteuid` is
/// called directly.
#[cfg(unix)]
fn skip_if_root(test: &str, reason: &str) -> bool {
    extern "C" {
        fn geteuid() -> u32;
    }
    // SAFETY: geteuid takes no arguments, cannot fail, and touches no memory.
    if unsafe { geteuid() } == 0 {
        announce_skip(test, reason);
        true
    } else {
        false
    }
}

/// Sets the Unix permission mode of `path`.
#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("set the directory mode");
}

/// V12: an existing directory with mode 0o000 cannot be listed. The scan returns
/// `InstallKeyUnavailable`, with `path` equal to the directory as the caller passed
/// it and a `detail` that starts with `list the key directory: `. The scan does not
/// return `None` here, because a directory it could not read might hold an estate.
/// The mode is restored to 0o700 before the assertions run. Skipped under euid 0.
#[cfg(unix)]
#[test]
fn v12_unlistable_directory_throws_install_key_unavailable() {
    if skip_if_root(
        "v12_unlistable_directory_throws_install_key_unavailable",
        "euid 0 lists a chmod 000 directory, so this case proves nothing as root",
    ) {
        return;
    }
    let scratch = Scratch::new("v12-unlistable");
    let dir = scratch.path().join("keys");
    std::fs::create_dir(&dir).expect("create the key directory");
    set_mode(&dir, 0o000);
    let result = encrypted_estate_in(&dir);
    set_mode(&dir, 0o700);
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, dir.display().to_string(), "path is the directory as passed");
            assert!(
                detail.starts_with("list the key directory: "),
                "detail was {detail:?}"
            );
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
}
