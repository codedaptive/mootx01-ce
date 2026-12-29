//! The filesystem calls the swap and its unwind make.

use std::path::Path;

/// The filesystem calls the swap and its unwind make. `StdSwapOps` is the
/// production implementation. The tests inject failures through another one.
pub(crate) trait SwapOps {
    /// Renames `from` to `to`, replacing `to` when it exists.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()>;
    /// Makes `link` a second directory entry for the file at `original`.
    fn hard_link(&self, original: &Path, link: &Path) -> std::io::Result<()>;
    /// Removes the directory entry at `path`. A symlink is removed, not followed.
    fn remove_file(&self, path: &Path) -> std::io::Result<()>;
}
