// installed_share/current_executable.rs — the running executable.

use std::path::PathBuf;

/// The running executable, or `None` when the platform cannot say.
pub fn current_executable() -> Option<PathBuf> {
    std::env::current_exe().ok()
}
