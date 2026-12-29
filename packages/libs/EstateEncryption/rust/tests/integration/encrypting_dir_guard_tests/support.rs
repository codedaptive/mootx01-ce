//! What the directory-guard vectors share: the estate name and key, the planted
//! directory and its check, the recording daemon and trash seams, and the swap fixture.

use crate::test_support::entry_names;
use estate_encryption::*;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The estate file name every case uses.
pub(super) const ESTATE: &str = "estate.sqlite";

/// The key every migrate call uses. The export needs a valid 32-byte key, and no
/// assertion depends on its value.
pub(super) const KEY: [u8; 32] = [7u8; 32];

/// The bytes of the file a planted directory holds. The tests check these bytes, not
/// just the name, because a directory that is emptied and recreated would keep its
/// name.
const INNER: &[u8] = b"a file inside a directory that must survive";

/// Creates a directory at `path` holding one regular file, `inner`, with `INNER`.
pub(super) fn planted_directory(path: &Path) {
    std::fs::create_dir(path).expect("create the planted directory");
    std::fs::write(path.join("inner"), INNER).expect("write the file inside it");
}

/// Fails the test unless `dir` is still a directory whose only entry is `inner`, with
/// the bytes it was planted with. The check uses lstat, so a directory that has been
/// replaced by a file or a link does not pass.
pub(super) fn assert_planted_directory_intact(dir: &Path) {
    let meta = std::fs::symlink_metadata(dir)
        .unwrap_or_else(|e| panic!("{} must still exist: {e}", dir.display()));
    assert!(meta.is_dir(), "{} must still be a directory", dir.display());
    assert_eq!(
        entry_names(dir),
        vec![OsString::from("inner")],
        "{} must still hold its one file",
        dir.display()
    );
    assert_eq!(
        std::fs::read(dir.join("inner")).expect("read the inner file"),
        INNER,
        "the file inside {} must keep its bytes",
        dir.display()
    );
}

/// A daemon seam that records every call, in order. Any call at all leaves a
/// non-empty log. `is_running` answers true, so a guard that was missing would go on
/// to stop the daemon, and the log would show it.
pub(super) fn recording_daemon() -> (DaemonControl, Arc<Mutex<Vec<&'static str>>>) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let (on_running, on_stop, on_start) = (log.clone(), log.clone(), log.clone());
    let daemon = DaemonControl::new(
        Box::new(move || {
            on_running.lock().unwrap().push("is_running");
            true
        }),
        Box::new(move || {
            on_stop.lock().unwrap().push("stop");
            true
        }),
        Box::new(move || {
            on_start.lock().unwrap().push("start");
            true
        }),
    );
    (daemon, log)
}

/// Fails the test unless `result` is the refusal that names `expected`. The text is
/// `Path::display` of the path, unescaped, as the directory refusal carries it.
pub(super) fn assert_directory_refusal(
    result: MigrationResult<(VerificationCounts, SwapOutcome)>,
    expected: &Path,
) {
    let expected_text = expected.display().to_string();
    match result {
        Err(MigrationError::EncryptingPathIsDirectory { path }) => {
            assert_eq!(path, expected_text, "the refusal must name the directory");
        }
        other => panic!(
            "expected EncryptingPathIsDirectory naming {expected_text:?}, got {other:?}"
        ),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// R-213: the swap names. M-4 checks the three `.pre-encryption` names, and the
// reporting swap keeps a directory at any of them. R-243 (no_sibling_preclean.rs) adds
// the cases where the estate has no sibling.
// ─────────────────────────────────────────────────────────────────────────────

/// The three swap names, in the order `migrate` checks them after the two `.encrypting`
/// names: the aside link, then the sidelined `-wal` and `-shm`.
pub(super) const SWAP_SUFFIXES: [&str; 3] =
    [".pre-encryption", ".pre-encryption-wal", ".pre-encryption-shm"];

/// The plaintext original's bytes in the swap vectors.
pub(super) const ORIGINAL_BYTES: &[u8] = b"plaintext original bytes";

/// The plaintext `-wal` sibling's bytes in the swap vectors.
pub(super) const WAL_BYTES: &[u8] = b"plaintext wal sibling bytes";

/// The plaintext `-shm` sibling's bytes in the swap vectors.
pub(super) const SHM_BYTES: &[u8] = b"plaintext shm sibling bytes";

/// The encrypted copy's bytes. A successful swap puts them on the canonical path.
pub(super) const COPY_BYTES: &[u8] = b"encrypted copy bytes";

/// Stale bytes in a regular file at a swap name (W2). The swap's pre-clean removes it.
pub(super) const STALE_BYTES: &[u8] = b"stale bytes at a swap name";

/// The path of `<estate>` with `suffix` appended, in `dir`.
pub(super) fn family_path(dir: &Path, suffix: &str) -> PathBuf {
    dir.join(format!("{ESTATE}{suffix}"))
}

/// The M-4 refusal line for `path`, as `migrate` words it. The same text T4 pins.
pub(super) fn directory_refusal_text(path: &Path) -> String {
    let path = path.display();
    format!(
        "refusing to migrate: {path} is a directory, not a leftover encryption copy. \
         MOOTx01 never deletes a directory there. Nothing was changed. Move it aside, \
         then start again."
    )
}

/// The trash seam that retains the original, boxed as `TrashItem`.
pub(super) fn retain_trash() -> TrashItem {
    Box::new(retain_original)
}

/// A trash seam that records every path it is offered, and retains it. The returned log
/// stays empty when the seam is never called.
pub(super) fn recording_trash() -> (TrashItem, Arc<Mutex<Vec<PathBuf>>>) {
    let log: Arc<Mutex<Vec<PathBuf>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = log.clone();
    let trash: TrashItem = Box::new(move |path: &Path| {
        seen.lock().unwrap().push(path.to_path_buf());
        retain_original(path)
    });
    (trash, log)
}

/// The bytes the swap leaves at a swap name after a successful swap: the plaintext
/// original at `<estate>.pre-encryption`, and the `-wal` or `-shm` sibling at its
/// sidelined name.
pub(super) fn sidelined_bytes(suffix: &str) -> &'static [u8] {
    match suffix {
        ".pre-encryption" => ORIGINAL_BYTES,
        ".pre-encryption-wal" => WAL_BYTES,
        _ => SHM_BYTES,
    }
}

/// Plants the swap fixture, with no SQLite: the plaintext original, its `-wal` and `-shm`
/// siblings as regular files, and the encrypted copy at `<estate>.encrypting`. The
/// siblings are planted so that each is moved aside and the tests can check where it ends.
/// The sidelined pre-clean runs whether or not a sibling exists (R-243), so a test that
/// needs a sibling absent removes it after this call, as the R-243 tests do. Returns the
/// estate path and the copy path.
pub(super) fn plant_swap_fixture(dir: &Path) -> (PathBuf, PathBuf) {
    let original = dir.join(ESTATE);
    std::fs::write(&original, ORIGINAL_BYTES).expect("write the plaintext original");
    std::fs::write(family_path(dir, "-wal"), WAL_BYTES).expect("write the -wal sibling");
    std::fs::write(family_path(dir, "-shm"), SHM_BYTES).expect("write the -shm sibling");
    let copy = family_path(dir, ".encrypting");
    std::fs::write(&copy, COPY_BYTES).expect("write the encrypted copy");
    (original, copy)
}

/// Fails the test unless `path` is a regular file (lstat, so a link or a directory does
/// not pass) holding `bytes`.
pub(super) fn assert_regular_file_holds(path: &Path, bytes: &[u8]) {
    let meta = std::fs::symlink_metadata(path)
        .unwrap_or_else(|e| panic!("{} must exist: {e}", path.display()));
    assert!(
        meta.file_type().is_file(),
        "{} must be a regular file, not a directory or a link",
        path.display()
    );
    assert_eq!(
        std::fs::read(path).expect("read the file"),
        bytes,
        "{} must keep its bytes",
        path.display()
    );
}
