//! The per-user systemd unit folder.

use std::path::{Path, PathBuf};

/// `~/.config/systemd/user/`
pub fn systemd_user_dir(home: &Path) -> PathBuf {
    home.join(".config/systemd/user")
}
