//! Undoes a failed swap.

use crate::{SwapOps, UnwindReport, remove_if_present, sibling};
use std::path::{Path, PathBuf};

/// Undoes a failed swap through `ops` and reports what it could not undo. Each
/// sidelined sibling moves back, in reverse move order. The encrypted copy and
/// its `-wal`, `-shm` and `-journal` are removed, and NotFound counts as removed.
/// Every move-back and every copy removal is attempted, even after an earlier one
/// failed. The aside link is removed only when `linked` (step 2 made it) and every
/// move-back and copy removal succeeded. After any such failure its removal is
/// not attempted, and the link stays. A failed step leaves its file where it is
/// and is named in `failures`.
pub(crate) fn unwind_swap(
    ops: &impl SwapOps,
    aside: &Path,
    encrypted_copy: &Path,
    moved: &[(&'static str, PathBuf, PathBuf)],
    linked: bool,
) -> UnwindReport {
    let mut failures = Vec::new();
    let mut stuck = vec![false; moved.len()];

    for (i, (_, sibling_path, sidelined)) in moved.iter().enumerate().rev() {
        if let Err(e) = ops.rename(sidelined, sibling_path) {
            failures.push(format!(
                "could not move {} back to {}: {e}",
                sidelined.display(),
                sibling_path.display()
            ));
            stuck[i] = true;
        }
    }

    let copy_paths = std::iter::once(encrypted_copy.to_path_buf()).chain(
        ["-wal", "-shm", "-journal"]
            .into_iter()
            .map(|suffix| sibling(encrypted_copy, suffix)),
    );
    for path in copy_paths {
        if let Err(e) = remove_if_present(ops, &path) {
            failures.push(format!(
                "could not remove the encrypted copy {}: {e}",
                path.display()
            ));
        }
    }

    let mut kept = Vec::new();
    if linked {
        // The aside link is removed only when nothing above failed. Otherwise it
        // stays, with the siblings that did not move back.
        let aside_removed = if failures.is_empty() {
            match remove_if_present(ops, aside) {
                Ok(()) => true,
                Err(e) => {
                    failures.push(format!(
                        "could not remove the aside link {}: {e}",
                        aside.display()
                    ));
                    false
                }
            }
        } else {
            false
        };
        if !aside_removed {
            kept.push(aside.display().to_string());
        }
    }
    for ((_, _, sidelined), stays) in moved.iter().zip(stuck) {
        if stays {
            kept.push(sidelined.display().to_string());
        }
    }

    UnwindReport { failures, kept }
}
