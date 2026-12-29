use std::path::PathBuf;

use crate::runtime_state::STATE;

/// The canonical path the runtime was loaded from, or `None` before a successful load.
pub fn loaded_library_path() -> Option<PathBuf> {
    STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).loaded.clone()
}
