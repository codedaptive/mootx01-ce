use std::path::Path;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::comparable::comparable;
use super::normalize;
use super::resolve_through_links::resolve_through_links;

impl EstateCatalog {
    pub(crate) fn refuse_inside_install_tree_of(path: &Path, home: Option<&Path>) -> Result<(), EstateCatalogError> {
        let Some(tree) = Self::install_tree_of(home) else {
            return Ok(());
        };
        let absolute = std::env::current_dir().map(|cwd| cwd.join(path)).unwrap_or_else(|_| path.to_path_buf());
        let resolved_tree = comparable(&resolve_through_links(&tree, 0));
        let resolved_path = comparable(&resolve_through_links(&absolute, 0));
        if resolved_path.starts_with(&resolved_tree) {
            return Err(EstateCatalogError::InsideInstallTree { path: normalize(&absolute), tree });
        }
        Ok(())
    }
}
