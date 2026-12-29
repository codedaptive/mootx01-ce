//! The manager port file's path.

use std::path::{Path, PathBuf};

/// `<data>/mgr.port`
pub fn mgr_port_file(data: &Path) -> PathBuf {
    data.join("mgr.port")
}
