// novel_pool_submitter/configured_pool_directory.rs — configured_pool_directory, the Linux and Windows pool directory rule.

use super::{CONFIGURATION_LATTICE_FOLDER, POOL_FOLDER};
use std::path::{Path, PathBuf};

/// The Linux and Windows rule: `<configuration>/lattice/pool`.
pub fn configured_pool_directory(configuration_directory: &Path) -> PathBuf {
    configuration_directory
        .join(CONFIGURATION_LATTICE_FOLDER)
        .join(POOL_FOLDER)
}
