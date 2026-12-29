//! The trash seam that retains the original beside the estate.

use std::path::{Path, PathBuf};

/// Retains the original beside the estate instead of trashing it, and reports
/// where it stayed. This is the default where no system Trash exists.
pub fn retain_original(url: &Path) -> std::io::Result<PathBuf> {
    Ok(url.to_path_buf())
}
