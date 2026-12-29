use std::path::Path;

use genius_locus_kit::EstateCatalog;

pub struct InstallTreeHomeOverride;

impl InstallTreeHomeOverride {
    pub fn set(home: &Path) -> Self {
        EstateCatalog::set_install_tree_home_override(Some(home.to_path_buf()));
        InstallTreeHomeOverride
    }
}

impl Drop for InstallTreeHomeOverride {
    fn drop(&mut self) { EstateCatalog::set_install_tree_home_override(None); }
}
