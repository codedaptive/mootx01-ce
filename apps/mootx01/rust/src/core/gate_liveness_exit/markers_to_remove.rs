//! core/gate_liveness_exit/markers_to_remove.rs — the listed markers the gate
//! liveness exit removes once the kept markers are taken out.

use std::path::PathBuf;

/// `listed` with, for each entry of `kept` in turn, the last remaining listed
/// copy equal to it dropped; the order is otherwise unchanged, and a kept path
/// that is not listed changes nothing.
///
/// Why the last copy: a mount skipped as ServedDirectory repeats an estate that
/// is already served, so its marker is the estate.pid its record names (AriaMcpKit
/// rust/src/runtime/served_repeat.rs, the ServedDirectory skip `run_mounted_with` takes): the
/// served estate's path when the directory is spelled the same way. The list is
/// ordered served marker, mount markers, port file, so dropping the last copy
/// still removes the served or opened estate's marker once. A differently spelled
/// repeat is another path to the same file: its own listed copy is the one
/// dropped, so the served copy alone is removed.
pub(super) fn markers_to_remove(listed: &[PathBuf], kept: &[PathBuf]) -> Vec<PathBuf> {
    let mut remaining = listed.to_vec();
    for marker in kept {
        if let Some(index) = remaining.iter().rposition(|listed| listed == marker) {
            remaining.remove(index);
        }
    }
    remaining
}

#[cfg(test)]
#[path = "markers_to_remove_tests.rs"]
mod tests;
