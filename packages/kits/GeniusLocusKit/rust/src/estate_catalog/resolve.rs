// resolve: a path with its links resolved, or normalised when absent.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::normalize;

/// The path with symbolic links resolved when it exists, normalised as given
/// when it does not (a transient attach may name a directory not yet created).
pub(super) fn resolve(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| normalize(path))
}
