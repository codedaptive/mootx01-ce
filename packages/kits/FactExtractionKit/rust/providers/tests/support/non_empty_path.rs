//! Converts a present, non-empty OS string to a path. The integration,
//! validation and main programs include this file by `#[path]`; it is no test
//! target of its own.

use std::ffi::OsString;
use std::path::PathBuf;

/// The path `value` names, or `None` when it is absent or empty. Any other
/// value, whitespace included, is kept as it is, as Swift's `isEmpty` check
/// keeps it.
pub fn non_empty_path(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}
