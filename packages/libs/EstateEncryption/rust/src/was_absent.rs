//! Whether a path is positively absent.

use crate::is_present;
use std::path::Path;

/// True only when `path` is positively absent. An error from `is_present` counts
/// as present, so a sibling that cannot be checked is never removed on failure.
pub(crate) fn was_absent(path: &Path) -> bool {
    matches!(is_present(path), Ok(false))
}
