use std::path::Path;
use std::path::PathBuf;

use super::EstateCatalog;

const INSTALL_TREE_FOLDER: &str = ".mootx01";

impl EstateCatalog {
    pub fn install_tree() -> Option<PathBuf> {
        Self::install_tree_of(Self::install_tree_home().as_deref())
    }

    pub(crate) fn install_tree_of(home: Option<&Path>) -> Option<PathBuf> {
        home.filter(|home| home.is_absolute()).map(|home| home.join(INSTALL_TREE_FOLDER))
    }
}
