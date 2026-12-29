//! The sidecar's path.

use std::path::{Path, PathBuf};

/// Path of the sensitivity-hashes sidecar file in the mootx01 data directory.
///
/// Lives next to the estate catalog so the CLI can read it without opening
/// any estate. Named distinctly from the estate file so it is not
/// accidentally treated as an estate.
pub fn hashes_path(data_dir: &Path) -> PathBuf {
    data_dir.join("sensitivity_hashes.json")
}
