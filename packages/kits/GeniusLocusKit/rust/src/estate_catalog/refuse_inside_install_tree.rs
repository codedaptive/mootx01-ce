use std::path::Path;

use super::EstateCatalog;
use super::EstateCatalogError;

impl EstateCatalog {
    pub fn refuse_inside_install_tree(path: &Path) -> Result<(), EstateCatalogError> {
        Self::refuse_inside_install_tree_of(path, Self::install_tree_home().as_deref())
    }
}
