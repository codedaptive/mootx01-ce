//! The trash seam's type.

use std::path::{Path, PathBuf};

/// Trash seam. Returns where the item ended up.
pub type TrashItem = Box<dyn Fn(&Path) -> std::io::Result<PathBuf> + Send + Sync>;
