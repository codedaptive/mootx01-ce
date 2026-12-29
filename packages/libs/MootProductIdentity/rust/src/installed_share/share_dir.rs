// installed_share/share_dir.rs — the installed share directory.

use super::install_dir;
use std::path::{Path, PathBuf};

/// The installed share directory, `<install dir>/../share/mootx01`.
pub fn share_dir(executable: &Path) -> PathBuf {
    let install = install_dir(executable);
    install.parent().unwrap_or(&install).join("share").join("mootx01")
}
