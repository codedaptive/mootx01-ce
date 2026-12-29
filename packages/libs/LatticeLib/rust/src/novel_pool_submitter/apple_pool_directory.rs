// novel_pool_submitter/apple_pool_directory.rs — apple_pool_directory, the Apple pool directory rule.

use super::POOL_FOLDER;
use std::path::{Path, PathBuf};

/// The Apple rule: `<Application Support>/com.mootx01.lattice/pool`, and the
/// one place this port reads the product identity's `LATTICE_FOLDER`.
pub fn apple_pool_directory(application_support: &Path) -> PathBuf {
    application_support
        .join(moot_product_identity::storage::LATTICE_FOLDER)
        .join(POOL_FOLDER)
}
