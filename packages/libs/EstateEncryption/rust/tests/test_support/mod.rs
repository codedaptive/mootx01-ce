//! Test helpers shared by the crate's lib unit tests and its integration program.
//!
//! `src/lib.rs` includes this file as `crate::test_support` under `#[cfg(test)]`, and
//! `tests/integration/main.rs` includes it by `#[path]` as `crate::test_support`. One
//! copy serves both programs, so a helper the two need is written once (small-files
//! rule 5). Crate items are named `estate_encryption::…`: in the integration program
//! that is the crate itself, and the lib's test build declares
//! `extern crate self as estate_encryption`, so the same path resolves there too,
//! private items included (they are reached from a module inside the crate). A
//! program that uses only part of this surface would warn on the rest.
#![allow(dead_code)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Process-wide counter, so temp directories never collide across parallel tests.
pub static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty directory unique to this call (tag + pid + counter).
pub fn fresh_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "ee-install-key-{tag}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A key directory and a backup folder location (not yet created) side by
/// side in one fresh scratch directory.
pub fn setup(tag: &str) -> (PathBuf, PathBuf, estate_encryption::InstallKeyBackup) {
    let root = fresh_dir(tag);
    let keys = root.join("estates");
    std::fs::create_dir_all(&keys).unwrap();
    let folder = root.join("backup");
    (keys, folder.clone(), estate_encryption::InstallKeyBackup::Directory(folder))
}

/// The permission bits of the entry at `path`, read without following a link.
#[cfg(unix)]
pub fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777
}

/// The inode of the entry at `path`, read without following a link. An entry that
/// was replaced has a different number, so a test compares it before and after.
#[cfg(unix)]
pub fn inode(path: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(path).unwrap().ino()
}

pub fn assert_unavailable<T: std::fmt::Debug>(
    result: estate_encryption::MigrationResult<T>,
    path: &Path,
    expected_detail: &str,
) {
    match result {
        Err(estate_encryption::MigrationError::InstallKeyUnavailable { path: actual, detail }) => {
            assert_eq!(actual, path.display().to_string());
            assert_eq!(detail, expected_detail);
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
}

pub const KEY_A: [u8; 32] = [0xA5; 32];
pub const KEY_B: [u8; 32] = [0x5A; 32];

/// Sorted names of the entries in `dir`, so a refusal can prove it added none.
/// `OsString` keeps a name that is not valid UTF-8 in the comparison instead of
/// hiding it.
pub fn entry_names(dir: &Path) -> Vec<OsString> {
    let mut names: Vec<OsString> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    names
}

/// Scratch directory for one test, removed on drop, so a failing assertion leaves
/// nothing behind. The name carries the test's tag, this process's id and
/// `COUNTER`, so parallel tests, two scratch directories in one test and a re-run
/// never share one.
pub struct Scratch(pub PathBuf);

impl Scratch {
    /// A fresh, empty directory for `tag`, replacing any leftover from an earlier run.
    pub fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "estate-encryption-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// The directory's path.
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A minimal plaintext estate at `dir/estate.sqlite` carrying the four gated tables
/// with known row counts (`drawers` rows in drawers, kg_facts 6, tunnels 2). The
/// substrate schema is not required: the migration primitives operate on files and
/// counts, never on row semantics.
pub fn make_plaintext_estate(dir: &Path, drawers: usize) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = estate_encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY, adjectiveBitmap INTEGER);
         CREATE TABLE kg_facts (id TEXT PRIMARY KEY);
         CREATE TABLE tunnels (id TEXT PRIMARY KEY);
         CREATE TABLE recall_trace (id TEXT PRIMARY KEY);",
    )
    .unwrap();
    for i in 0..drawers {
        conn.execute(
            "INSERT INTO drawers VALUES (?1, ?2);",
            rusqlite::params![format!("drawer-{i}"), i as i64],
        )
        .unwrap();
    }
    for i in 0..6 {
        conn.execute("INSERT INTO kg_facts VALUES (?1);", [format!("fact-{i}")]).unwrap();
    }
    for i in 0..2 {
        conn.execute("INSERT INTO tunnels VALUES (?1);", [format!("tunnel-{i}")]).unwrap();
    }
    path
}

/// A plaintext estate with one table and three rows, written with no key and no WAL.
/// Its main file starts with the plaintext SQLite header, so `detect_estate_file_state`
/// reads it as `Plaintext`.
pub fn plaintext_source(dir: &Path) -> PathBuf {
    let path = dir.join("estate.sqlite");
    let conn = estate_encryption::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch(
        "CREATE TABLE drawers (id TEXT PRIMARY KEY);
         INSERT INTO drawers VALUES ('a'), ('b'), ('c');",
    )
    .unwrap();
    path
}

// ── Backup record write helpers ─────────────────────────────────────────────

/// The record name the write-helper tests use: the FNV-1a-64 name of
/// `/estates`, the vector pinned in the unit test `fnv1a64_known_vectors`
/// (src/install_key_tests/record_name.rs), so it has the shape of a real record name.
pub const FIXTURE_RECORD_NAME: &str = "0dbd0cd0df43b013";

/// Bytes standing in for a backup record: 32 key bytes then a path, the shape
/// of a real record. The helper writes whatever bytes it is given.
pub fn record_fixture() -> Vec<u8> {
    let mut bytes = KEY_B.to_vec();
    bytes.extend_from_slice(b"/estates");
    bytes
}

/// True for 16 lowercase hex digits, the shape of every record name.
pub fn is_record_name_shape(text: &str) -> bool {
    text.len() == 16 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The rename seam for every case where the link answers for itself (it
/// succeeds, or fails with an errno that is not link-unsupported): the rename
/// must never be reached there, so reaching it fails the test.
pub fn rename_not_reached(temp: &Path, final_path: &Path) -> std::io::Result<()> {
    panic!("the no-replace rename was reached ({temp:?} -> {final_path:?}) where the link answers")
}

/// Assert `temp` is the backup staging temp for the fixture record in
/// `folder`: `.<record_name>.<16 lowercase hex>.tmp`, never a record name.
pub fn assert_backup_temp_name(temp: &Path, folder: &Path) {
    assert_eq!(temp.parent(), Some(folder), "the temp lives in the backup folder");
    let name = temp.file_name().unwrap().to_str().unwrap();
    let prefix = format!(".{FIXTURE_RECORD_NAME}.");
    let random = name
        .strip_prefix(prefix.as_str())
        .and_then(|rest| rest.strip_suffix(".tmp"))
        .unwrap_or_else(|| panic!("temp name {name:?} is not .<record_name>.<random>.tmp"));
    assert!(is_record_name_shape(random), "the random part is 16 lowercase hex, got {random:?}");
    assert!(!is_record_name_shape(name), "the temp name must not read as a record name: {name}");
}

// Errno values both programs inject: the key create's staging and publish failures
// and its link-unsupported refusal (unit), the backup record's publish (F1 V1-V6)
// and the staging close errors (C1-C3) (integration). EPERM, EXDEV, ENOTSUP and
// EOPNOTSUPP are the crate's own (`link_errno`, re-exported under `test-seams`, or
// by a private path in the unit build without it), so the tests inject exactly the
// values the classification reads. ENOTSUP and EOPNOTSUPP are one value on Linux, so
// the vectors iterate over the list and never assert the values are distinct. EIO is
// no crate constant: 5 on Darwin and Linux. The errno is injected as a raw OS error;
// the classification reads the raw value, not the error kind. An errno only one
// program uses is declared or imported in that program's file.
#[cfg(unix)]
pub(crate) use estate_encryption::{ENOTSUP, EOPNOTSUPP, EPERM, EXDEV};
#[cfg(unix)]
pub const EIO: i32 = 5;

/// The close step a staging close test hands `stage_temp_with`: the real
/// `close_observed` closes the file, then EIO is reported, as a close(2) that
/// returned a deferred write error would. close(2) on a local temp does not
/// fail, so only the error is forced; the write, the fsync and the handling of
/// the close's result are production's.
#[cfg(unix)]
pub fn close_reporting_eio(file: std::fs::File) -> std::io::Result<()> {
    estate_encryption::close_observed(file).expect("the real close of a local temp succeeds");
    Err(std::io::Error::from_raw_os_error(EIO))
}

/// The staging a close test passes as the stage seam: production
/// `stage_temp_with` whose close step reports EIO.
#[cfg(unix)]
pub fn stage_with_close_error(file: std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
    estate_encryption::stage_temp_with(file, bytes, close_reporting_eio)
}
