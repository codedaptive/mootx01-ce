//! Removes an entry, counting NotFound as success.

use crate::SwapOps;
use std::path::Path;

/// Removes the entry at `path` through `ops`. NotFound is success: the entry is
/// already gone, which is what removal was for.
pub(crate) fn remove_if_present(ops: &impl SwapOps, path: &Path) -> std::io::Result<()> {
    match ops.remove_file(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
