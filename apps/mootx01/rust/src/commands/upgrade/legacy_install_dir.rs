use std::path::{Path, PathBuf};

pub(crate) fn legacy_install_dir(local_app_data: &Path) -> PathBuf {
    local_app_data.join("Programs").join("mootx01")
}
