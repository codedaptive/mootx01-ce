//! Reads a port file.

use std::fs;
use std::path::Path;

/// Read a port file. None when absent or malformed.
pub fn read_port_file(path: &Path) -> Option<u16> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}
