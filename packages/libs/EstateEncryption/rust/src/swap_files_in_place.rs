//! The file work of the swap.

use crate::{MigrationResult, StdSwapOps, swap_files_in_place_with};
use std::path::{Path, PathBuf};

/// Steps 1–3 of the swap: the file work that puts the encrypted copy on the
/// canonical path. Returns the aside path of the plaintext original and each
/// sibling that moved, as `(suffix, sibling, sidelined)` triples in move order
/// (`-wal` before `-shm`). The suffix travels with the move, so the caller
/// reports it without re-deriving it from a path.
///
/// FILE WORK ONLY: the caller (`migrate`) owns the daemon lifecycle and has
/// already stopped it — before the export, so no write can land in the
/// original after the copy was taken. Trashing is not done here; it is
/// `swap_in_encrypted_copy_reporting`'s step 4.
///
/// Sequence. The canonical path holds a complete, openable estate at every
/// instant, on every platform: the original until the rename in step 3, then the
/// encrypted copy. The canonical entry is never removed first. Step 1 relies on
/// the export's checkpoint having left the main file complete without its
/// siblings.
///
///   1. clear each sidelined name, then move the original's `-wal`/`-shm` sibling
///      aside if present
///   2. HARD-LINK the original to the aside name, so the original's bytes have
///      two directory entries before step 3
///   3. `rename()` the encrypted copy onto the canonical path. `std::fs::rename`
///      replaces an existing destination, as its documentation states. No test in
///      this crate exercises the Windows case.
///
/// A failure in 1–3 returns `SwapFailed` after an unwind (`unwind_swap`). The
/// unwind moves each sidelined sibling back, removes the encrypted copy with its
/// `-wal`, `-shm` and `-journal`, and removes the aside link only when step 2 made
/// it and every earlier unwind step succeeded. A failed unwind step is named in
/// the detail. If the unwind does not finish, the aside link (when step 2 made it)
/// and each sibling still at its sidelined path stay on disk, and the detail names
/// them. A failure in steps 1 or 2 leaves the canonical file unchanged. A failure
/// in step 3 leaves the canonical file holding the original, because the rename
/// did not land.
pub(crate) fn swap_files_in_place(
    original: &Path,
    encrypted_copy: &Path,
) -> MigrationResult<(PathBuf, Vec<(&'static str, PathBuf, PathBuf)>)> {
    swap_files_in_place_with(original, encrypted_copy, &StdSwapOps)
}
