//! `ScratchDir`'s `Drop`: removes the tree on a pass and on a panic alike.

use super::ScratchDir;

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Best effort. A root that was never created, or already removed, is not an error.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
