//! The path of the install key file in a directory.

use crate::INSTALL_KEY_FILE_NAME;
use std::path::{Path, PathBuf};

/// Path of the install key file for databases held in `directory`.
pub fn install_key_path(directory: &Path) -> PathBuf {
    directory.join(INSTALL_KEY_FILE_NAME)
}
