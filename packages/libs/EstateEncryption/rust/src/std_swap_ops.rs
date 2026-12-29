//! The production `SwapOps`.

use crate::SwapOps;
use std::path::Path;

/// The production `SwapOps`: each call is the `std::fs` function of the same name.
pub(crate) struct StdSwapOps;

impl SwapOps for StdSwapOps {
    /// Forwards to `std::fs::rename`.
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }

    /// Forwards to `std::fs::hard_link`.
    fn hard_link(&self, original: &Path, link: &Path) -> std::io::Result<()> {
        std::fs::hard_link(original, link)
    }

    /// Forwards to `std::fs::remove_file`.
    fn remove_file(&self, path: &Path) -> std::io::Result<()> {
        std::fs::remove_file(path)
    }
}
