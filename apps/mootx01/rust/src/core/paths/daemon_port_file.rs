//! The daemon port file's path.

use std::path::{Path, PathBuf};

/// `<data>/daemon.port`
pub fn daemon_port_file(data: &Path) -> PathBuf {
    data.join("daemon.port")
}

#[cfg(test)]
#[path = "daemon_port_file_tests.rs"]
mod tests;
