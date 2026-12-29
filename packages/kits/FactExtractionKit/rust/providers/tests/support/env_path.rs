//! The path an environment variable names. The integration and validation
//! programs both include this file by `#[path]`; it is no test target of its
//! own.

use crate::non_empty_path::non_empty_path;
use std::path::PathBuf;

/// The path the environment variable `name` names, or `None` when it is
/// unset or empty: an empty value counts as unset, as in the Swift port.
pub fn env_path(name: &str) -> Option<PathBuf> {
    non_empty_path(std::env::var_os(name))
}
