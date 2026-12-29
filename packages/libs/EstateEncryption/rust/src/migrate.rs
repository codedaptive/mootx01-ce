//! The end-to-end conversion of a plaintext estate.

use crate::{DaemonControl, MigrationError, MigrationResult, SwapFiles, SwapOutcome, TrashItem, VerificationCounts, check_linked_engine, encrypting_path_directory, export_encrypted_copy, remove_database, sibling, swap_in_encrypted_copy_reporting, verify_encrypted_copy};
use std::path::Path;

/// End-to-end conversion for a plaintext estate at `estate_path`:
/// stop daemon → clone → verify → swap → restart, with `key` already
/// provisioned by the caller (key custody belongs to the caller; this crate
/// never touches a keychain). The trash seam runs inside the swap, before the
/// daemon restarts. The returned `SwapOutcome` reports where the aside original
/// and each sidelined sibling ended up, as `swap_in_encrypted_copy_reporting`
/// returns them. Errors on any failure that left the plaintext original in
/// place; the error says so explicitly.
///
/// The daemon stops BEFORE the export: never lose data. Stopping only at swap
/// time would leave a window where rows written after the copy was taken exist
/// only in the original that is displaced. With the daemon quiesced first, the
/// encrypted copy is complete relative to every write that ever committed.
///
/// The engine gate (`check_linked_engine`) is the first thing this function does,
/// before the encrypting-path guard, before any file is removed, and before the daemon
/// is queried or stopped. The gate runs three times on this path: here, in
/// `export_encrypted_copy` and in `verify_encrypted_copy`. The first run refuses a bad
/// engine, so the two inner runs only ever see one that passed.
pub fn migrate(
    estate_path: &Path,
    key: &[u8],
    daemon: &DaemonControl,
    trash: &TrashItem,
) -> MigrationResult<(VerificationCounts, SwapOutcome)> {
    check_linked_engine()?;
    // Refuse before anything is removed and before the daemon is queried or
    // stopped, when any of the five names is a directory: `<estate>.encrypting`,
    // `<estate>.encrypting-journal`, or a swap name, `<estate>.pre-encryption`,
    // `-wal` or `-shm`, whether or not the estate has that sibling. MOOTx01
    // never deletes a directory there, and the user moves it aside. The check is
    // lstat, so a symlink is not refused here.
    if let Some(dir) = encrypting_path_directory(estate_path) {
        return Err(MigrationError::EncryptingPathIsDirectory {
            path: dir.display().to_string(),
        });
    }

    let copy = sibling(estate_path, ".encrypting");
    // A stale copy from an interrupted earlier run is untrusted by definition —
    // regenerate rather than resume. `remove_database` clears the whole export
    // family, `-journal` included: the export refuses any leftover sibling. A
    // directory at `<estate>.encrypting-wal` or `-shm` is not refused by the
    // guard above: the removal leaves it in place and the export then refuses
    // it, so nothing is deleted either way.
    remove_database(&copy);

    // Quiesce FIRST, so nothing can write to the original once the clone
    // exists. Refusing to proceed when the daemon will not stop is the safe
    // direction: the estate itself is untouched, since the only thing removed so
    // far is the stale copy family above.
    let was_running = (daemon.is_running)();
    if was_running && !(daemon.stop)() {
        return Err(MigrationError::SwapFailed {
            detail: "the resident daemon would not stop; nothing was changed".into(),
        });
    }

    let run = (|| -> MigrationResult<(VerificationCounts, SwapFiles)> {
        export_encrypted_copy(estate_path, &copy, key)?;
        let counts = verify_encrypted_copy(estate_path, &copy, key)?;
        let files = swap_in_encrypted_copy_reporting(estate_path, &copy, trash)?;
        Ok((counts, files))
    })();

    match run {
        Ok((counts, files)) => {
            // Bring the daemon back over the encrypted estate. Failure here is
            // reported, never fatal: the migration itself has succeeded.
            let restarted = if was_running { (daemon.start)() } else { false };
            Ok((
                counts,
                SwapOutcome {
                    daemon_was_running: was_running,
                    daemon_restarted: restarted,
                    trashed_original_url: files.trashed_original_url,
                    untrashed_original_path: files.untrashed_original_path,
                    siblings: files.siblings,
                },
            ))
        }
        Err(e) => {
            // Every failure between stop and swap leaves the plaintext original
            // at the canonical path; put the daemon back over it.
            if was_running {
                let _ = (daemon.start)();
            }
            Err(e)
        }
    }
}
