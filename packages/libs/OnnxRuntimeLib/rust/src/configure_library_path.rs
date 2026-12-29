use std::path::PathBuf;

use crate::runtime_state::STATE;

/// Name the library the process will load, before any model loads;
/// `initialize(None)` uses it. The call loads nothing. Once a runtime is
/// loaded, a later call has no effect on `initialize(None)`, which returns the
/// loaded library. `initialize(Some(other))` reports `AlreadyLoadedFrom` only
/// for an absolute existing regular file whose canonical path differs from the
/// loaded one. The path checks run first: a relative path, a missing or non-file
/// path, or one that fails to canonicalize is `LibraryNotFound`, and then a
/// canonical path that is not valid UTF-8 is `LibraryPathNotUtf8`.
pub fn configure_library_path(path: impl Into<PathBuf>) {
    let mut state = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    state.configured = Some(path.into());
}
