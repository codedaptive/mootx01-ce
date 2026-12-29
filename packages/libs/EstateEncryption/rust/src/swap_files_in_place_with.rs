//! The body of the swap's file work, with the filesystem calls taken from a `SwapOps`.

use crate::{MigrationResult, SwapOps, sibling, swap_failed, unwind_swap};
use std::path::{Path, PathBuf};

/// The body of `swap_files_in_place`, with the filesystem calls taken from `ops`.
/// The sequence, and what a failure leaves on disk, are documented on
/// `swap_files_in_place`. The step-1 `symlink_metadata` calls stay on `std::fs`,
/// because they only inspect the sibling and sidelined names.
pub(crate) fn swap_files_in_place_with(
    original: &Path,
    encrypted_copy: &Path,
    ops: &impl SwapOps,
) -> MigrationResult<(PathBuf, Vec<(&'static str, PathBuf, PathBuf)>)> {
    let aside = sibling(original, ".pre-encryption");

    // 1. Clear each sidelined name before probing its sibling (R-213, R-243, § 7).
    //    A sibling of any type, a directory included, is moved and never removed.
    //    An unwind can move each back. One that cannot be moved back stays at its
    //    sidelined path, and the SwapFailed detail names it.
    let mut moved: Vec<(&'static str, PathBuf, PathBuf)> = Vec::new();
    for suffix in ["-wal", "-shm"] {
        let sidelined = sibling(&aside, suffix);
        // Refuse a directory before the unlink and the rename, with or without a
        // sibling (R-243). A rename of a directory sibling could otherwise replace
        // an empty directory at this name.
        if std::fs::symlink_metadata(&sidelined).is_ok_and(|m| m.is_dir()) {
            let unwound = unwind_swap(ops, &aside, encrypted_copy, &moved, false);
            return Err(swap_failed(
                format!("could not clear {}: it is a directory", sidelined.display()),
                unwound,
            ));
        }
        // § 7: unlink a stale file or symbolic link without following it, and discard
        // the result whether or not the original has this sibling. A file left by an
        // earlier swap was set aside after the export's checkpoint, so it holds no
        // committed row the canonical file lacks.
        let _ = ops.remove_file(&sidelined);
        let sib = sibling(original, suffix);
        // lstat, not `exists()`: `exists()` follows links and returns false on
        // every stat failure, so a dangling or looping link beside the original
        // would be skipped and never reported. Only a NotFound proves there is no
        // sibling. Any other outcome attempts the move; a move that fails takes
        // the SwapFailed path below and names the sibling.
        match std::fs::symlink_metadata(&sib) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            _ => {}
        }
        if let Err(e) = ops.rename(&sib, &sidelined) {
            let unwound = unwind_swap(ops, &aside, encrypted_copy, &moved, false);
            return Err(swap_failed(
                format!("could not set aside {}: {e}", sib.display()),
                unwound,
            ));
        }
        moved.push((suffix, sib, sidelined));
    }

    // 2. Second directory entry for the original's bytes.
    // Clears a stale aside left by an earlier swap; its error is discarded.
    // `remove_file` removes a file and unlinks a symlink without following it. A
    // directory stays in place, and the hard_link then fails with AlreadyExists,
    // so the swap takes the SwapFailed path below. A file left by an earlier swap
    // holds no committed row the canonical file lacks, so removing it loses none.
    let _ = ops.remove_file(&aside);
    if let Err(e) = ops.hard_link(original, &aside) {
        let unwound = unwind_swap(ops, &aside, encrypted_copy, &moved, false);
        return Err(swap_failed(
            format!("could not link the original aside: {e}"),
            unwound,
        ));
    }

    // 3. The swap itself: the copy is renamed onto the canonical path, which
    //    holds the original until this call lands. Nothing removes that entry
    //    first.
    if let Err(e) = ops.rename(encrypted_copy, original) {
        let unwound = unwind_swap(ops, &aside, encrypted_copy, &moved, true);
        return Err(swap_failed(
            format!("rename onto {} failed: {e}", original.display()),
            unwound,
        ));
    }

    Ok((aside, moved))
}
