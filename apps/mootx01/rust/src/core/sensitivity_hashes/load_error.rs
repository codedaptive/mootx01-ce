//! Why the sidecar could not be loaded.

use std::io;

mod display;

/// Why `load` could not produce the stored credentials.
#[derive(Debug)]
pub enum LoadError {
    /// The file exists but is not a readable version-1 sidecar. The string
    /// names what was wrong.
    Corrupt(String),
    /// The file exists but could not be read (permissions, I/O).
    Io(io::Error),
}
