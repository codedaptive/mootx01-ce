//! commands/models/rename.rs — the installer's rename seam.

use std::path::Path;

/// Rename a path (`std::fs::rename`; a seam so a test can fail a rename).
pub type Rename = Box<dyn Fn(&Path, &Path) -> std::io::Result<()>>;
