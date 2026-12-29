//! `ScratchDir`: a unique temp path that its guard removes on drop.

use std::path::PathBuf;

/// A unique path under `std::env::temp_dir()`, removed recursively on drop.
pub struct ScratchDir {
    pub(super) path: PathBuf,
}
