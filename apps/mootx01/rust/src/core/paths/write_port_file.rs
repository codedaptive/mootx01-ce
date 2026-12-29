//! Writes a port file.

use std::fs;
use std::io;
use std::path::Path;

/// Write a port file (creates the data dir if needed).
pub fn write_port_file(path: &Path, port: u16) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, format!("{port}\n"))
}
