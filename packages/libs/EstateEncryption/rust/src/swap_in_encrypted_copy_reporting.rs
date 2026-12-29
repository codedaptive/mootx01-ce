//! Swaps the verified encrypted copy onto the canonical path, reporting what the trash seam did.

use crate::{MigrationResult, SiblingOutcome, SwapFiles, TrashItem, classify_seam_answer, swap_files_in_place};
use std::path::Path;

/// Swap the verified encrypted copy onto the canonical estate path, reporting
/// what the seam did with the original and with every sidelined sibling. The
/// file work and its unwind are `swap_files_in_place`'s, and the caller owns the
/// daemon as described there.
///
/// Once the swap has landed, step 4 runs:
///
///   a. the aside original goes to the trash seam, and its answer is classified
///   b. every sibling moved in step 1, in move order, goes to the seam whatever
///      step a. returned, and each answer is classified against its sidelined
///      path
///
/// Each answer is classified against the path it was given. Three rules apply to
/// the original and to each sibling alike (SPEC § 5.3 step 4):
///
///   1. the seam fails: the file is left where it is, so it is reported
///      untrashed at its path
///   2. the seam returns the path it was given: the file was retained, so it is
///      reported untrashed at that path
///   3. the seam returns another path: the input path is checked with lstat
///      - not found: the file was trashed, so it is reported trashed at the
///        returned path
///      - still there, or lstat fails for any other reason: it is reported
///        untrashed at its path, since it cannot be shown to have moved
///
/// Paths are reported as text, via `Path::display().to_string()`. Nothing in
/// step 4 returns an error: by then the encrypted copy is in place, and a seam
/// failure is a report, not a failed swap.
pub fn swap_in_encrypted_copy_reporting(
    original: &Path,
    encrypted_copy: &Path,
    trash: &TrashItem,
) -> MigrationResult<SwapFiles> {
    let (aside, moved) = swap_files_in_place(original, encrypted_copy)?;

    // a. The plaintext original, at the aside path.
    let (trashed_original_url, untrashed_original_path) =
        classify_seam_answer(&aside, trash(&aside));

    // b. Every moved sibling, whatever a. returned. A refused original does not
    //    keep the siblings from being offered to the seam.
    let siblings = moved
        .iter()
        .map(|(suffix, _, sidelined)| {
            let (trashed_url, untrashed_path) =
                classify_seam_answer(sidelined, trash(sidelined));
            SiblingOutcome {
                suffix: suffix.to_string(),
                trashed_url,
                untrashed_path,
            }
        })
        .collect();

    Ok(SwapFiles {
        trashed_original_url,
        untrashed_original_path,
        siblings,
    })
}
